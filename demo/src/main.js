import example from "../example.json";
import { MatchMap } from "./map.js";
import workerCode from "worker-code";

const $ = (id) => document.getElementById(id);
const show = (element, visible) => { element.hidden = !visible; };

const MESSAGES = {
  type: "This is not a .replay file. Fortnite saves replays with the ending .replay.",
  unreadable: "This file cannot be read. It is not a Fortnite replay, or it is damaged.",
  failed: "Something went wrong while reading this file. It may be too large for this browser, or damaged.",
};
const PLATFORMS = {
  WIN: "PC", MAC: "Mac", PSN: "PlayStation", PS5: "PlayStation", XBL: "Xbox", XSX: "Xbox",
  SWT: "Switch", SWT2: "Switch 2", AND: "Android", IOS: "iOS",
};

let match, worker, sort = { by: "placement", down: false };
let time = 0, playing = false, lastFrame;

const map = new MatchMap($("map"), choose);
map.onMove = () => { showSelection(); showScale(); };

// Text from a replay is only ever set as text, never as HTML.
function element(tag, text, properties) {
  return Object.assign(document.createElement(tag), text === undefined ? {} : { textContent: text }, properties);
}

const nameOf = (player) => match.players[player]?.name || "Unnamed";
const clock = (seconds) => `${Math.floor(seconds / 60)}:${String(Math.floor(seconds % 60)).padStart(2, "0")}`;

// Opening files

function open(file) {
  if (!file) return;
  stop();
  if (!/\.replay$/i.test(file.name)) return fail("type");
  const url = URL.createObjectURL(new Blob([workerCode], { type: "text/javascript" }));
  worker = new Worker(url);
  URL.revokeObjectURL(url);
  worker.onmessage = ({ data }) => {
    if (data.stage) $("loading-text").textContent = data.stage;
    else if (data.match) { stop(); start(data.match); }
    else { stop(); console.warn(data.detail); fail(data.error); }
  };
  worker.onerror = (event) => { event.preventDefault(); stop(); fail("failed"); };
  worker.postMessage(file);
  $("loading-text").textContent = `${(file.size / 1e6).toFixed(1)} MB. Large replays take a few seconds.`;
  view("loading");
}

function stop() {
  worker?.terminate();
  worker = undefined;
  play(false);
}

function fail(kind) {
  view("start");
  $("message").textContent = MESSAGES[kind];
  show($("message"), true);
}

function view(name) {
  for (const id of ["start", "loading", "match"]) show($(id), id === name);
  show($("message"), false);
  show($("another"), name === "match");
}

function openExample() {
  stop();
  // Differences between whole numbers, in tenths, are smaller than the numbers themselves.
  const tracks = example.tracks.map((numbers) => {
    const track = new Float32Array(numbers.length);
    const sum = [0, 0, 0];
    numbers.forEach((n, i) => { track[i] = (sum[i % 3] += n) / 10; });
    return track;
  });
  start({ ...example, tracks });
}

// The match

function start(loaded) {
  match = loaded;
  view("match");
  const { players, feed, zones, version, length, recordedBy } = match;
  const bots = players.filter((p) => p.isBot).length;
  const empty = !players.length;
  const eliminations = empty ? match.eliminationEvents : feed.filter((e) => e.kind === "Eliminated").length;
  const circles = new Set(zones.map((z) => `${z.x} ${z.y} ${z.nextRadius}`)).size;
  const facts = [
    ["Game version", version ?? "Unknown"],
    ["Recording", `${clock(length)} min`],
    ["Players", empty ? "Not recorded" : bots ? `${players.length} (${bots} bots)` : players.length],
    ["Eliminations", eliminations],
  ];
  if (!empty) facts.push(["Storm circles", circles || "None recorded"]);
  if (recordedBy !== null) facts.push(["Recorded by", nameOf(recordedBy)]);
  if (match.example) facts.push(["Example", "Real match, made-up names"]);
  $("summary").replaceChildren(...facts.map(([name, value]) => {
    const group = element("div");
    group.append(element("dt", name), element("dd", value));
    return group;
  }));
  const note = empty
    ? "This replay has events, but no recording of the match itself, so there are no players and no map. Some server replays are like that."
    : match.incomplete ? "Parts of this replay could not be read, so something may be missing." : "";
  $("note").textContent = note;
  show($("note"), note);
  show($("columns"), !empty);
  $("match-title").focus({ preventScroll: true });
  scrollTo(0, 0);
  if (empty) return;

  $("time").max = length;
  $("search").value = "";
  map.load(match);
  showRows();
  showFeed();
  // At the beginning, everybody is still in the bus or before it.
  seek(length / 3);
  choose(null);
}

function seek(to) {
  time = Math.min(match.length, Math.max(0, to));
  $("time").value = time;
  $("time").setAttribute("aria-valuetext", clock(time));
  $("clock").textContent = `${clock(time)} / ${clock(match.length)}`;
  map.time = time;
  map.draw();
  // Marks the last entry of the kill feed.
  let now = null;
  for (const entry of $("entries").children) {
    if (match.feed[entry.dataset.index].time > time) break;
    now = entry;
  }
  const before = $("entries").querySelector(".now");
  if (before !== now) {
    before?.classList.remove("now");
    now?.classList.add("now");
  }
}

function play(on) {
  if (on && time >= match.length) seek(0);
  if (on && !playing) {
    lastFrame = undefined;
    requestAnimationFrame(frame);
  }
  playing = on;
  $("play").textContent = on ? "Pause" : "Play";
}

function frame(now) {
  if (!playing) return;
  if (lastFrame !== undefined) seek(time + Math.min(0.25, (now - lastFrame) / 1000) * $("speed").value);
  lastFrame = now;
  if (time >= match.length) play(false);
  else requestAnimationFrame(frame);
}

function showScale() {
  const step = map.gridStep;
  if (!map.scale) return;
  $("scale-bar").style.width = `${step * map.scale}px`;
  $("scale-text").textContent = step >= 1000 ? `${step / 1000} km` : `${step} m`;
}

// Choosing players

/** Chooses a player with the team, or nobody. Choosing the same player again ends it. */
function choose(player) {
  map.chosen = player === map.chosen ? null : player;
  const team = map.chosen === null ? null : match.players[map.chosen].team;
  map.team = new Set(map.chosen === null ? [] : [map.chosen]);
  // Some replays put many bots into one team.
  const mates = match.players.flatMap((p, i) => (team !== null && p.team === team ? [i] : []));
  if (mates.length <= 5) mates.forEach((i) => map.team.add(i));
  if (map.chosen === null) map.follow = false;
  for (const row of $("rows").children) {
    const index = +row.dataset.index;
    row.classList.toggle("chosen", index === map.chosen);
    row.classList.toggle("team", index !== map.chosen && map.team.has(index));
    row.querySelector("button").setAttribute("aria-pressed", index === map.chosen);
  }
  showFeed();
  showSelection();
  seek(time);
}

function showSelection() {
  const box = $("selection");
  if (!match || map.chosen === null || map.chosen === undefined) {
    box.replaceChildren(element("span", "Choose a player on the map or in the list to see their way.", { className: "hint" }));
    return;
  }
  const mates = [...map.team].filter((i) => i !== map.chosen).map(nameOf);
  const parts = [element("strong", nameOf(map.chosen))];
  if (mates.length) parts.push(element("span", `with ${mates.join(", ")}`, { className: "hint" }));
  const follow = element("button", "Follow", { type: "button", onclick: () => {
    map.follow = !map.follow;
    if (map.follow && map.scale < 0.6) map.scale = 0.6;
    showSelection();
    showScale();
    map.draw();
  } });
  follow.setAttribute("aria-pressed", map.follow);
  parts.push(follow, element("button", "Clear", { type: "button", onclick: () => choose(null) }));
  // Keeps the keyboard focus, since the buttons are new.
  const focused = [...box.querySelectorAll("button")].indexOf(document.activeElement);
  box.replaceChildren(...parts);
  if (focused >= 0) box.querySelectorAll("button")[focused]?.focus();
}

// Lists

function showRows() {
  const { by, down } = sort;
  const value = ({ player, index }) => ({
    name: nameOf(index).toLowerCase(), platform: PLATFORMS[player.platform] ?? player.platform,
  }[by] ?? player[by]);
  const rows = match.players.map((player, index) => ({ player, index }));
  rows.sort((a, b) => {
    const [x, y] = [value(a), value(b)];
    // Without a value always last.
    if (x === null || y === null) return (x === null) - (y === null);
    return (x < y ? -1 : x > y ? 1 : 0) * (down ? -1 : 1) || b.player.kills - a.player.kills;
  });
  $("rows").replaceChildren(...rows.map(({ player, index }) => {
    const row = element("tr");
    row.dataset.index = index;
    const name = element("td");
    const button = element("button", nameOf(index), { type: "button", onclick: () => choose(index) });
    if (player.isBot) button.append(element("span", " bot", { className: "bot" }));
    button.setAttribute("aria-pressed", index === map.chosen);
    name.append(button);
    row.append(element("td", player.placement ?? "–"), name, element("td", player.team ?? "–"),
      element("td", player.kills), element("td", PLATFORMS[player.platform] ?? player.platform ?? "–"));
    row.classList.toggle("chosen", index === map.chosen);
    row.classList.toggle("team", index !== map.chosen && map.team.has(index));
    return row;
  }));
  for (const head of document.querySelectorAll("th")) {
    if (head.dataset.sort === by) head.setAttribute("aria-sort", down ? "descending" : "ascending");
    else head.removeAttribute("aria-sort");
  }
  filterRows();
}

function filterRows() {
  const text = $("search").value.trim().toLowerCase();
  let found = 0;
  for (const row of $("rows").children) {
    const fits = nameOf(row.dataset.index).toLowerCase().includes(text);
    show(row, fits);
    found += fits;
  }
  show($("no-rows"), !found);
}

function describe({ kind, player, by, left, distance }) {
  const name = nameOf(player);
  if (kind === "Revived") return `${name} is back`;
  if (left) return `${name} left the match`;
  const verb = kind === "Downed" ? "downed" : "eliminated";
  if (by === null) return `${name} was ${verb}`;
  if (by === player) return `${name} ${verb} themself`;
  return `${nameOf(by)} ${verb} ${name}${distance >= 1 ? ` from ${Math.round(distance)} m` : ""}`;
}

/** All entries, or those of the chosen team. */
function showFeed() {
  const entries = match.feed.flatMap((entry, index) => {
    if (map.team.size && !map.team.has(entry.player) && !map.team.has(entry.by)) return [];
    const item = element("li");
    item.dataset.index = index;
    const button = element("button", undefined, { type: "button", onclick: () => { play(false); seek(entry.time); } });
    button.append(element("time", clock(entry.time)), element("span", describe(entry)));
    item.append(button);
    return [item];
  });
  $("entries").replaceChildren(...entries);
  show($("no-entries"), !entries.length);
}

function openTab(tab) {
  for (const other of document.querySelectorAll("[role=tab]")) {
    const chosen = other === tab;
    other.setAttribute("aria-selected", chosen);
    other.tabIndex = chosen ? 0 : -1;
    show($(other.getAttribute("aria-controls")), chosen);
  }
  tab.focus();
}

// Events

$("choose").onclick = $("another").onclick = () => $("file").click();
$("file").onchange = ({ target }) => { open(target.files[0]); target.value = ""; };
$("example").onclick = openExample;
$("cancel").onclick = () => { stop(); view("start"); };
$("play").onclick = () => play(!playing);
$("time").oninput = ({ target }) => seek(+target.value);
$("search").oninput = filterRows;
for (const head of document.querySelectorAll("th")) {
  head.querySelector("button").onclick = () => {
    const by = head.dataset.sort;
    // The most kills are more interesting than the fewest.
    sort = { by, down: sort.by === by ? !sort.down : by === "kills" };
    showRows();
  };
}
for (const tab of document.querySelectorAll("[role=tab]")) {
  tab.onclick = () => openTab(tab);
  tab.onkeydown = ({ key }) => {
    if (key === "ArrowLeft" || key === "ArrowRight") openTab(tab.nextElementSibling ?? tab.previousElementSibling);
  };
}
const actions = { in: () => map.zoom(1.5), out: () => map.zoom(1 / 1.5), reset: () => map.reset(), turn: () => map.turn() };
for (const button of document.querySelectorAll("[data-map]")) {
  button.onclick = () => { actions[button.dataset.map](); showScale(); };
}
$("map").addEventListener("wheel", showScale);
$("map").addEventListener("pointermove", showScale);
$("map").addEventListener("keydown", showScale);
new ResizeObserver(() => { if (match) showScale(); }).observe($("map"));

addEventListener("dragover", (event) => { event.preventDefault(); document.body.classList.add("over"); });
addEventListener("dragleave", (event) => { if (!event.relatedTarget) document.body.classList.remove("over"); });
addEventListener("drop", (event) => {
  event.preventDefault();
  document.body.classList.remove("over");
  open(event.dataTransfer.files[0]);
});
