import { EmptyPage } from "../../components/EmptyPage";
import { pageById } from "../../lib/pages";
import { useProject } from "../../store/project";
import { ProjectStart } from "./ProjectStart";

/** Library: the project start view until a project is open, then the photos. */
export function LibraryPage() {
  const current = useProject((s) => s.current);
  if (!current) return <ProjectStart />;

  return (
    <EmptyPage
      page={pageById("library")}
      context={<span className="truncate text-base text-dim">{current.name}</span>}
    />
  );
}
