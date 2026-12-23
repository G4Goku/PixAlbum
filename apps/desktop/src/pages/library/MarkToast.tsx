import { Toast } from "../../components/Toast";
import { useMarks } from "../../store/marks";

/** What the last mark, undo or redo did, shown briefly over the photos. */
export function MarkToast({ raised }: { raised: boolean }) {
  const message = useMarks((s) => s.message);
  const key = useMarks((s) => s.messageKey);
  return <Toast message={message} messageKey={key} raised={raised} />;
}
