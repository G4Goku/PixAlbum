import type { PaletteCommand } from "./palette";

export interface ExportActions {
  /** An album is open, so there is one to export. */
  albumOpen: boolean;
  exportAlbum: () => void;
  checkAlbum: () => void;
  showExports: () => void;
  makeProof: () => void;
  showProof: () => void;
  importComments: () => void;
  /** Some spread has open client comments. */
  hasComments: boolean;
  nextComment: () => void;
  /** A proof is shared on the studio's network. */
  sharing: boolean;
  shareProof: () => void;
  stopShare: () => void;
  makeCarousel: () => void;
  makeContactSheet: () => void;
}

/** Export commands for the palette's Album group, offered while an album is open. */
export function buildExportCommands(a: ExportActions): PaletteCommand[] {
  if (!a.albumOpen) return [];
  const cmd = (id: string, label: string, run: () => void, keywords: string[]): PaletteCommand => ({
    id: `export.${id}`,
    group: "Album",
    label,
    run,
    keywords,
  });
  return [
    cmd("start", "Export album", a.exportAlbum, ["print", "lab", "jpeg", "tiff", "files"]),
    cmd("check", "Check album for print", a.checkAlbum, ["preflight", "problems", "resolution"]),
    cmd("show", "Show exports", a.showExports, ["folder", "files", "explorer"]),
    cmd("proof", "Make a client proof", a.makeProof, [
      "proof",
      "client",
      "share",
      "flipbook",
      "review",
    ]),
    cmd("proof-show", "Show the latest client proof", a.showProof, ["proof", "client", "folder"]),
    cmd("comments", "Import client comments", a.importComments, [
      "proof",
      "client",
      "feedback",
      "notes",
    ]),
    ...(a.hasComments
      ? [cmd("comments-next", "Next client comment", a.nextComment, ["proof", "feedback", "pin"])]
      : []),
    a.sharing
      ? cmd("share-stop", "Stop sharing the proof", a.stopShare, ["lan", "network", "qr", "wifi"])
      : cmd("share", "Share the proof on this network", a.shareProof, [
          "lan",
          "qr",
          "wifi",
          "phone",
          "tablet",
          "client",
        ]),
    cmd("carousel", "Make a social carousel", a.makeCarousel, [
      "instagram",
      "post",
      "slides",
      "swipe",
      "share",
    ]),
    cmd("contact", "Make a contact sheet of the album", a.makeContactSheet, [
      "pdf",
      "print",
      "a4",
      "a3",
      "overview",
    ]),
  ];
}
