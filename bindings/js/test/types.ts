// Only compiled, to check that the type definitions work as intended.
import { readFile } from "node:fs/promises";
import { type MatchData, Replay, ReplayError } from "../index.js";

const replay = await Replay.parse(await readFile("match.replay"));
const ticks: bigint | null = replay.info.timestampTicks;

for (const event of replay.events) {
  if (event.type === "Elimination") {
    const killer: string | null = event.data.eliminator.id.value;
    // @ts-expect-error: this belongs to a different kind of event
    event.data.radius;
  } else if (event.type === "Timecode") {
    const time: bigint = event.data;
  }
}

const data: MatchData = replay.matchData();
const x: number | undefined = data.players[0]?.positions[0]?.location.x;
const message: string = new ReplayError("damaged").message;
// @ts-expect-error: only `Replay.parse` creates replays
new Replay();
// @ts-expect-error: a path is not enough
Replay.parse("match.replay");
