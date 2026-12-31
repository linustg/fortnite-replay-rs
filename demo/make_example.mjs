// Makes example.json from a replay, without names or ids: `node make_example.mjs match.replay`.
// The names are made up, and the order of the players and the numbers of the teams are random.
import { readFile, writeFile } from "node:fs/promises";
import { Replay } from "../bindings/js/index.js";
import { summarize } from "./src/summarize.js";

const FIRST = ["Swift", "Quiet", "Lucky", "Brave", "Sunny", "Rusty", "Cosmic", "Fuzzy", "Golden", "Sneaky", "Jolly", "Mighty"];
const SECOND = ["Otter", "Falcon", "Badger", "Panda", "Lynx", "Walrus", "Gecko", "Heron", "Moose", "Raven", "Turtle"];

const replay = await Replay.parse(await readFile(process.argv[2]));
const match = summarize(replay, replay.matchData());

/** Leaves out positions on a nearly straight line, but never for more than three seconds. */
function thin(track) {
  const at = (i) => track.subarray(i * 3, i * 3 + 3);
  const kept = [];
  let last = 0;
  for (let i = 0; i < track.length / 3; i++) {
    const [t0, x0, y0] = at(last);
    const end = i + 1 < track.length / 3 ? at(i + 1) : null;
    const straight = end && end[0] - t0 <= 2.9 && track.subarray(last * 3, i * 3 + 3).every((_, n, part) => {
      if (n % 3) return true;
      const share = (part[n] - t0) / (end[0] - t0 || 1);
      return Math.hypot(x0 + (end[1] - x0) * share - part[n + 1], y0 + (end[2] - y0) * share - part[n + 2]) < 3;
    });
    if (i === 0 || !straight) {
      kept.push(...at(i));
      last = i;
    }
  }
  const sum = [0, 0, 0];
  return kept.map((n, i) => {
    const whole = Math.round(n * 10), step = whole - sum[i % 3];
    sum[i % 3] = whole;
    return step;
  });
}

function shuffled(values) {
  const order = values.map((value) => [Math.random(), value]);
  return order.sort(([a], [b]) => a - b).map(([, value]) => value);
}

const order = shuffled(match.players.map((_, i) => i));
const newIndex = (old) => (old === null ? null : order.indexOf(old));
const teams = shuffled([...new Set(match.players.map((p) => p.team))]);
// 12 and 11 have no common factor, so this gives 132 different names.
const players = order.map((old, i) => ({
  ...match.players[old], name: FIRST[i % 12] + SECOND[i % 11], team: teams.indexOf(match.players[old].team) + 1,
}));
const feed = match.feed.map((entry) => ({ ...entry, player: newIndex(entry.player), by: newIndex(entry.by) }));
// The storm is recorded every second. Every third is enough, but the first of each circle has to stay.
const zones = match.zones.filter((zone, i, all) => i % 3 === 0 || zone.x !== all[i - 1].x || zone.nextRadius !== all[i - 1].nextRadius);
const round = (key, value) => (typeof value === "number" ? Math.round(value * 10) / 10 : value);
const example = {
  ...match, example: true, recordedBy: newIndex(match.recordedBy), players, feed, zones,
  tracks: order.map((old) => thin(match.tracks[old])),
};
await writeFile(new URL("example.json", import.meta.url), JSON.stringify(example, round) + "\n");
