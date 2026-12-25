import { commands } from "@pixalbum/bindings";
import { create } from "zustand";
import { errorMessage, inApp } from "../lib/app";
import { useAlbum } from "./album";
import { useJobs, waitForJob } from "./jobs";
import { useProject } from "./project";
import { useUi } from "./ui";

interface SampleState {
  /** What is happening while the sample is made ("Making 40 sample photos"), or null. */
  step: string | null;
  /**
   * Opens the sample project. The first time: generated photos in their own folder, imported,
   * and an Auto-Built album, opened on the Design page.
   */
  open: () => Promise<void>;
}

export const useSample = create<SampleState>()((set, get) => ({
  step: null,

  open: async () => {
    if (!inApp || get().step) return;
    const project = useProject.getState();
    set({ step: "Making the sample photos" });
    try {
      const sample = await commands.sampleProjectOpen();
      useProject.setState({ current: sample.project, error: null });
      // Summaries of ended jobs belong to the project that was open before.
      useJobs.getState().clearEnded();
      void project.load();
      if (!sample.fresh) return;

      set({ step: "Importing the sample photos" });
      const id = await commands.importStart([sample.photos], false);
      const job = await waitForJob(id);
      if (job.state !== "done") {
        useAlbum.getState().say(`The sample photos were not imported: ${job.message}`);
        return;
      }

      set({ step: "Building the sample album" });
      const view = await commands.sampleAlbumBuild();
      useUi.getState().goTo("design");
      useAlbum.getState().adopt(view, "Sample wedding built by Auto Build. Ctrl+Z undoes it.");
    } catch (err) {
      useProject.setState({ error: errorMessage(err) });
    } finally {
      set({ step: null });
    }
  },
}));
