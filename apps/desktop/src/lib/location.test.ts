import { describe, expect, it } from "vitest";
import { cloudSyncWarning } from "./location";

describe("cloudSyncWarning", () => {
  it("warns for cloud-synced folders only", () => {
    expect(cloudSyncWarning("C:\\Users\\a\\OneDrive\\Documents\\PixAlbum")).not.toBeNull();
    expect(cloudSyncWarning("C:\\Users\\a\\OneDrive - Studio\\Shoots")).not.toBeNull();
    expect(cloudSyncWarning("/Users/a/Dropbox/PixAlbum")).not.toBeNull();
    expect(cloudSyncWarning("D:\\Shoots\\PixAlbum")).toBeNull();
    expect(cloudSyncWarning("")).toBeNull();
  });
});
