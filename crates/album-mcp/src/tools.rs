//! The four tools. Argument doc comments are the descriptions Claude reads with every request,
//! so they stay short; the filter syntax is in the server instructions, sent once.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use album_catalog::{
    Catalog, FILTER_HELP, MarkSet, PhotoSort, library_counts, list_photos, photo_rows, read_marks,
};
use album_jobs::JobState;
use rmcp::handler::server::{router::tool::ToolRouter, wrapper::Parameters};
use rmcp::model::{Implementation, ServerCapabilities, ServerConfig};
use rmcp::{ServerHandler, schemars, tool, tool_handler, tool_router};
use serde::Deserialize;

use crate::deliver::{DeliverArgs, deliver};
use crate::host::Host;
use crate::text::{self, photo_id};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const MAX_WAIT: Duration = Duration::from_secs(20);

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub(crate) struct StatusArgs {
    /// Seconds to wait for running jobs to finish first (max 20).
    pub wait_s: Option<u32>,
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub(crate) struct PhotosArgs {
    /// Filter, e.g. `rating>=3 and flag:pick`. Empty: all photos.
    #[serde(rename = "where")]
    pub filter: Option<String>,
    /// Comma list of id,name,folder,date,time,rating,flag,label,camera,size,keywords,missing.
    /// Default id,name,time,rating,flag,label.
    pub fields: Option<String>,
    /// time (default), name, rating or imported; -rating for descending.
    pub sort: Option<String>,
    /// Rows per page: default 50, max 200.
    pub limit: Option<u32>,
    /// next= value from the previous page.
    pub cursor: Option<String>,
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub(crate) struct MarkArgs {
    /// Photo ids, e.g. ["p0412", "p0415"].
    pub ids: Option<Vec<String>>,
    /// Or a filter: marks every matching photo.
    #[serde(rename = "where")]
    pub filter: Option<String>,
    /// 0-5 stars; 0 clears.
    pub rating: Option<u8>,
    /// pick, reject or none.
    pub flag: Option<String>,
    /// red, yellow, green, blue, purple or none.
    pub label: Option<String>,
    /// true: undo the last change to marks (made here or in the app) instead.
    pub undo: Option<bool>,
}

#[derive(Clone)]
pub(crate) struct Tools {
    host: Arc<dyn Host>,
    #[expect(dead_code, reason = "read by the code #[tool_handler] generates")]
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl Tools {
    pub(crate) fn new(host: Arc<dyn Host>) -> Self {
        Self {
            host,
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "PixAlbum status: open project, photo counts, jobs.")]
    pub(crate) async fn status(
        &self,
        Parameters(args): Parameters<StatusArgs>,
    ) -> Result<String, String> {
        let wait = Duration::from_secs(args.wait_s.unwrap_or(0).into()).min(MAX_WAIT);
        let started = Instant::now();
        while started.elapsed() < wait && self.jobs_running() {
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
        let host = Arc::clone(&self.host);
        blocking(move || {
            let jobs = host.jobs();
            let Some(project) = host.project() else {
                return Ok(text::status(VERSION, None, &jobs));
            };
            let catalog = open(&project.catalog)?;
            let counts = library_counts(catalog.conn()).map_err(|e| e.to_string())?;
            Ok(text::status(VERSION, Some((&project.name, &counts)), &jobs))
        })
        .await
    }

    #[tool(
        description = "List photos of the open project as a table: filter, fields, sort, pages."
    )]
    pub(crate) async fn photos(
        &self,
        Parameters(args): Parameters<PhotosArgs>,
    ) -> Result<String, String> {
        let fields = text::parse_fields(args.fields.as_deref())?;
        let (sort, descending) = text::parse_sort(args.sort.as_deref())?;
        let offset = text::parse_cursor(args.cursor.as_deref())?;
        let limit = text::clamp_limit(args.limit);
        let filter = args.filter.unwrap_or_default();
        let host = Arc::clone(&self.host);
        blocking(move || {
            let catalog = open_project(host.as_ref())?;
            let page = photo_rows(catalog.conn(), &filter, sort, descending, offset, limit)
                .map_err(|e| e.to_string())?;
            Ok(text::table(&page, &fields, offset))
        })
        .await
    }

    #[tool(
        description = "Rate, flag or label photos by ids or filter, as one undo step in the app; undo=true undoes."
    )]
    pub(crate) async fn mark(
        &self,
        Parameters(args): Parameters<MarkArgs>,
    ) -> Result<String, String> {
        let host = Arc::clone(&self.host);
        if args.undo == Some(true) {
            return blocking(move || Ok(host.undo()?.message)).await;
        }
        let set = MarkSet {
            rating: args.rating,
            flag: args.flag.as_deref().map(text::parse_flag).transpose()?,
            label: args.label.map(|l| l.trim().to_ascii_lowercase()),
        };
        set.check().map_err(|e| e.to_string())?;
        let ids = args.ids.as_deref().map(text::parse_ids).transpose()?;
        let filter = args.filter.filter(|f| !f.trim().is_empty());
        blocking(move || {
            let (ids, unknown) = {
                let catalog = open_project(host.as_ref())?;
                targets(&catalog, ids, filter)?
            };
            let mut out = if ids.is_empty() {
                "No photos to mark; nothing changed.".to_string()
            } else {
                let marked = host.mark(&ids, &set)?;
                match marked.changed as usize {
                    0 => format!("{}: nothing changed, they already were", marked.message),
                    n if n < ids.len() => {
                        format!("{} ({n} changed; the rest already were)", marked.message)
                    }
                    _ => marked.message,
                }
            };
            if !unknown.is_empty() {
                let shown: Vec<String> = unknown.iter().take(10).map(|id| photo_id(*id)).collect();
                out.push_str(&format!("\nNot in this project: {}", shown.join(" ")));
                if unknown.len() > 10 {
                    out.push_str(&format!(" and {} more", unknown.len() - 10));
                }
            }
            Ok(out)
        })
        .await
    }

    #[tool(
        description = "Check an album for print problems, or export it with its saved settings."
    )]
    pub(crate) async fn deliver(
        &self,
        Parameters(args): Parameters<DeliverArgs>,
    ) -> Result<String, String> {
        let host = Arc::clone(&self.host);
        blocking(move || deliver(host.as_ref(), args)).await
    }
}

impl Tools {
    fn jobs_running(&self) -> bool {
        self.host
            .jobs()
            .iter()
            .any(|j| j.state == JobState::Running)
    }
}

#[tool_handler]
impl ServerHandler for Tools {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("pixalbum", VERSION).with_title("PixAlbum"))
            .with_instructions(format!(
                "PixAlbum: the photo library of the project open in the app. Photo ids look like \
                 p0412. Filters (`where`): {FILTER_HELP}. Marks show in the app at once; undo with \
                 mark undo=true or Ctrl+Z in the app. deliver uses the export settings saved on the app's \
                 Export page; follow an export with status wait_s=20."
            ))
    }
}

/// The photos to mark (known ones) and the ids the project does not have.
fn targets(
    catalog: &Catalog,
    ids: Option<Vec<i64>>,
    filter: Option<String>,
) -> Result<(Vec<i64>, Vec<i64>), String> {
    let conn = catalog.conn();
    match (ids, filter) {
        (Some(_), Some(_)) => Err("Give ids or where, not both.".into()),
        (None, None) => Err("Say which photos: ids, or where with a filter.".into()),
        (Some(ids), None) => {
            let known: HashSet<i64> = read_marks(conn, &ids)
                .map_err(|e| e.to_string())?
                .into_iter()
                .map(|(id, _)| id)
                .collect();
            Ok(ids.into_iter().partition(|id| known.contains(id)))
        }
        (None, Some(filter)) => {
            let list = list_photos(conn, &filter, PhotoSort::Imported, false)
                .map_err(|e| e.to_string())?;
            Ok((list.ids.into_iter().map(i64::from).collect(), Vec::new()))
        }
    }
}

fn open_project(host: &dyn Host) -> Result<Catalog, String> {
    let project = host
        .project()
        .ok_or("No project open: open one in PixAlbum first.")?;
    open(&project.catalog)
}

fn open(catalog: &std::path::Path) -> Result<Catalog, String> {
    Catalog::open(catalog).map_err(|e| format!("Could not read the project: {e}"))
}

/// Runs catalog work off the async threads.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|e| format!("PixAlbum stopped this call: {e}"))?
}

#[cfg(test)]
#[path = "tools_tests.rs"]
mod tests;
