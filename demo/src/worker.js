// Decodes the replay in the background, so that the page can still react.
import { Replay, ReplayError } from "../../bindings/js/index.js";
import { summarize } from "./summarize.js";

self.onmessage = async ({ data: file }) => {
  try {
    const replay = await Replay.parse(await file.arrayBuffer());
    self.postMessage({ stage: "Decoding the match…" });
    const match = summarize(replay, replay.matchData());
    self.postMessage({ match }, match.tracks.map((track) => track.buffer));
  } catch (error) {
    self.postMessage({ error: error instanceof ReplayError ? "unreadable" : "failed", detail: String(error?.message ?? error) });
  }
};
