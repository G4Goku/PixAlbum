import type { SheetPaper, SheetPictures } from "@pixalbum/bindings";
import { useContactSheet } from "../store/contactSheet";
import { Choice } from "./Choice";

const PAPERS: { value: SheetPaper; label: string }[] = [
  { value: "a4", label: "A4" },
  { value: "a3", label: "A3" },
];
const PICTURES: { value: SheetPictures; label: string }[] = [
  { value: "large", label: "Large" },
  { value: "medium", label: "Medium" },
  { value: "small", label: "Small" },
];

/** A contact sheet's paper and how large its pictures are. */
export function SheetChoices() {
  const paper = useContactSheet((s) => s.paper);
  const pictures = useContactSheet((s) => s.pictures);
  const change = useContactSheet((s) => s.change);
  return (
    <>
      <Choice
        label="Paper"
        value={paper}
        options={PAPERS}
        onChange={(value) => change({ paper: value })}
      />
      <Choice
        label="Pictures"
        value={pictures}
        options={PICTURES}
        onChange={(value) => change({ pictures: value })}
      />
    </>
  );
}
