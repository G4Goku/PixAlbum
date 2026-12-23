import type { JobProgress, ProjectInfo } from "@pixalbum/bindings";
import { describe, expect, it } from "vitest";
import { importRunning, photoCountLine, withPhotoCount } from "./library";

const haldi: ProjectInfo = { name: "Haldi", path: "D:/p/Haldi.pxa", photoCount: 0 };

const job = (kind: JobProgress["kind"], state: JobProgress["state"]): JobProgress => ({
  id: 1,
  kind,
  state,
  done: 0,
  total: 0,
  message: "",
});

describe("library", () => {
  it("updates the photo count of the open project only", () => {
    expect(withPhotoCount(haldi, "D:/p/Haldi.pxa", 200)?.photoCount).toBe(200);
    expect(withPhotoCount(haldi, "D:/p/Reception.pxa", 200)).toBe(haldi);
    expect(withPhotoCount(haldi, "D:/p/Haldi.pxa", 0)).toBe(haldi);
    expect(withPhotoCount(null, "D:/p/Haldi.pxa", 200)).toBeNull();
  });

  it("knows when an import is running", () => {
    expect(importRunning([job("import", "done"), job("previews", "running")])).toBe(false);
    expect(importRunning([job("import", "running")])).toBe(true);
  });

  it("counts photos in words", () => {
    expect(photoCountLine(1, "en")).toBe("1 photo");
    expect(photoCountLine(2031, "en")).toBe("2,031 photos");
  });
});
