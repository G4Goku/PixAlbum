import { useProject } from "../../store/project";
import { LibraryHome } from "./LibraryHome";
import { ProjectStart } from "./ProjectStart";

/** Library: the project start view until a project is open, then the project's photos. */
export function LibraryPage() {
  const current = useProject((s) => s.current);
  return current ? <LibraryHome project={current} /> : <ProjectStart />;
}
