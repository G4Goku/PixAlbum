//! The tools and help resources. Argument doc comments are the descriptions Claude reads with
//! every request, so they stay short; the filter and op syntax are resources, read when needed.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use album_catalog::{
    Catalog, FILTER_HELP, MarkSet, PhotoSort, library_counts, list_photos, photo_rows, read_marks,
};
use album_jobs::JobState;
use album_library::{OPS_HELP, expand_shortlist};
use rmcp::handler::server::{router::tool::ToolRouter, wrapper::Parameters};
use rmcp::model::{
    CallToolResult, ContentBlock, GetPromptRequestParams, GetPromptResponse, Implementation,
    ListPromptsResult, ListResourcesResult, PaginatedRequestParams, ReadResourceRequestParams,
    ReadResourceResponse, ReadResourceResult, Resource, ResourceContents, ServerCapabilities,
    ServerConfig,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler, schemars, tool, tool_handler, tool_router};
use serde::Deserialize;
use serde_json::Value;

use crate::deliver::{DeliverArgs, deliver};
use crate::design::{self, BuildArgs, EditArgs};
use crate::host::Host;
use crate::prompts;
use crate::text::{self, photo_id};
use crate::view::{ViewArgs, Viewed, base64, view};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const MAX_WAIT: Duration = Duration::from_secs(20);
const OPS_URI: &str = "pixalbum://help/ops";
const FILTER_URI: &str = "pixalbum://help/filter";
const SHORTLIST_HELP: &str = "In photos and view also shortlist:250: about that many of the best, \
spread over the day, without faults, extra burst shots and rejects; picks and stars always in.";

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub(crate) struct StatusArgs {
    /// Seconds to wait for jobs first (max 20).
    pub wait_s: Option<u32>,
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub(crate) struct PhotosArgs {
    /// Filter, e.g. `rating>=3 and flag:pick`. Empty: all photos.
    #[serde(rename = "where")]
    pub filter: Option<String>,
    /// Comma list; default id,name,time,rating,flag,label; also folder,date,camera,size,keywords,
    /// missing,score,issues,dup.
    pub fields: Option<String>,
    /// time (default), name, rating, score, imported; -score for descending.
    pub sort: Option<String>,
    /// Rows a page: 50, max 200.
    pub limit: Option<u32>,
    /// next= from the page before.
    pub cursor: Option<String>,
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub(crate) struct MarkArgs {
    /// e.g. ["p0412", "p0415"].
    pub ids: Option<Vec<String>>,
    /// Or a filter: marks every match.
    #[serde(rename = "where")]
    pub filter: Option<String>,
    /// 0-5 stars; 0 clears.
    pub rating: Option<u8>,
    /// pick, reject or none.
    pub flag: Option<String>,
    /// red, yellow, green, blue, purple or none.
    pub label: Option<String>,
    /// true: undo the last marks instead.
    pub undo: Option<bool>,
}

#[derive(Clone)]
pub(crate) struct Tools {
    host: Arc<dyn Host>,
    /// Built once, with lean schemas; `#[tool_handler]` would otherwise build a fresh one for
    /// every request.
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl Tools {
    pub(crate) fn new(host: Arc<dyn Host>) -> Self {
        Self {
            host,
            tool_router: Self::lean_router(),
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
            let mut out = text::status(VERSION, Some((&project.name, &counts)), &jobs);
            let own: Vec<String> = host
                .looks()
                .project_entries()
                .into_iter()
                .map(|l| l.id)
                .collect();
            if !own.is_empty() {
                out.push_str(&format!("\nproject looks: {}", own.join(" ")));
            }
            out.push_str(&text::own_fonts(&host.fonts()));
            Ok(out)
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
            let filter = expand_shortlist(&catalog, &filter).map_err(|e| e.to_string())?;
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
        description = "Preflight an album, export it with its saved settings, or make a client proof."
    )]
    pub(crate) async fn deliver(
        &self,
        Parameters(args): Parameters<DeliverArgs>,
    ) -> Result<String, String> {
        let host = Arc::clone(&self.host);
        blocking(move || deliver(host.as_ref(), args)).await
    }

    #[tool(description = "Auto Build a new album or rebuild one; gives its outline.")]
    pub(crate) async fn build(
        &self,
        Parameters(args): Parameters<BuildArgs>,
    ) -> Result<String, String> {
        let host = Arc::clone(&self.host);
        blocking(move || {
            let catalog = open_project(host.as_ref())?;
            design::build(host.as_ref(), &catalog, args)
        })
        .await
    }

    #[tool(
        description = "Change spreads with ops: photos, hero, layout, crop, frames, text, background, swap, move…; one undo step, live in the app."
    )]
    pub(crate) async fn edit(
        &self,
        Parameters(args): Parameters<EditArgs>,
    ) -> Result<String, String> {
        let host = Arc::clone(&self.host);
        blocking(move || design::edit(host.as_ref(), args)).await
    }

    #[tool(description = "An album as text, or an image of its spreads or of photos.")]
    pub(crate) async fn view(
        &self,
        Parameters(args): Parameters<ViewArgs>,
    ) -> Result<CallToolResult, String> {
        let host = Arc::clone(&self.host);
        let viewed = blocking(move || {
            let catalog = match args.needs_catalog() {
                true => Some(open_project(host.as_ref())?),
                false => None,
            };
            view(host.as_ref(), catalog.as_ref(), args)
        })
        .await?;
        Ok(CallToolResult::success(match viewed {
            Viewed::Outline(text) => vec![ContentBlock::text(text)],
            Viewed::Sheet { jpeg, legend } => vec![
                ContentBlock::image(base64(&jpeg), "image/jpeg"),
                ContentBlock::text(legend),
            ],
        }))
    }
}

impl Tools {
    /// The tools with schemas Claude reads in every request, without what it does not need: the
    /// $schema line, number formats and bounds (the tools check values themselves) and null in
    /// optional types.
    pub(crate) fn lean_router() -> ToolRouter<Self> {
        let mut router = Self::tool_router();
        for route in router.map.values_mut() {
            let mut schema = (*route.attr.input_schema).clone();
            schema.remove("$schema");
            if let Some(Value::Object(props)) = schema.get_mut("properties") {
                props.values_mut().for_each(lean);
            }
            route.attr.input_schema = Arc::new(schema);
        }
        router
    }

    fn jobs_running(&self) -> bool {
        self.host
            .jobs()
            .iter()
            .any(|j| j.state == JobState::Running)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Tools {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_prompts()
                .build(),
        )
            .with_server_info(Implementation::new("pixalbum", VERSION).with_title("PixAlbum"))
            .with_instructions(format!(
                "PixAlbum: the photo library of the project open in the app. Photo ids look like \
                 p0412. Filters (`where`): {FILTER_HELP}. Marks show in the app at once; undo with \
                 mark undo=true or Ctrl+Z in the app. deliver uses the export settings saved on the app's \
                 Export page; follow an export with status wait_s=20. Albums: build makes one, edit \
                 changes spreads (ops: {OPS_URI}), view outlines it; changes show live in the app. \
                 Prompts: design_album (from a brief) and review_album."
            ))
    }

    async fn list_prompts(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, ErrorData> {
        Ok(ListPromptsResult::with_all_items(prompts::list()))
    }

    async fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<GetPromptResponse, ErrorData> {
        prompts::get(&request.name, request.arguments.as_ref())
            .map(Into::into)
            .map_err(|why| ErrorData::invalid_params(why, None))
    }

    async fn list_resources(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        Ok(ListResourcesResult::with_all_items(vec![
            Resource::new(OPS_URI, "edit ops")
                .with_description("Syntax of the edit tool's ops")
                .with_mime_type("text/plain"),
            Resource::new(FILTER_URI, "photo filters")
                .with_description("Syntax of where= filters")
                .with_mime_type("text/plain"),
        ]))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        let text = match request.uri.as_str() {
            OPS_URI => OPS_HELP.to_owned(),
            FILTER_URI => format!("Photo filters (where=): {FILTER_HELP}. {SHORTLIST_HELP}"),
            other => {
                return Err(ErrorData::resource_not_found(
                    format!("No resource {other}: {OPS_URI} or {FILTER_URI}."),
                    None,
                ));
            }
        };
        Ok(ReadResourceResult::new(vec![ResourceContents::text(text, request.uri)]).into())
    }
}

/// One property of a tool's schema, shortened.
fn lean(property: &mut Value) {
    let Value::Object(p) = property else {
        return;
    };
    for key in ["format", "minimum", "maximum"] {
        p.remove(key);
    }
    if let Some(Value::Array(types)) = p.get("type") {
        let kept: Vec<Value> = types.iter().filter(|t| *t != "null").cloned().collect();
        if let [one] = kept.as_slice() {
            p.insert("type".into(), one.clone());
        }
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
