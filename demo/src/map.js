/** Longest time between two positions for which the way between them is drawn, in seconds. */
const GAP = 3;
/** After this time without a position, a player is not drawn. */
const LOST = 30;
const CLICK = 16;

/** Index of the last position at or before this time, or -1. */
function indexAt(track, time) {
  let low = 0, high = track.length / 3;
  while (low < high) {
    const middle = (low + high) >> 1;
    if (track[middle * 3] <= time) low = middle + 1; else high = middle;
  }
  return low - 1;
}

/** Where the player is, and whether that is only the last known position. */
export function positionAt(track, time) {
  const i = indexAt(track, time) * 3;
  if (i < 0 || time - track[i] > LOST) return null;
  let [x, y] = [track[i + 1], track[i + 2]];
  const next = track[i + 3];
  if (next - track[i] <= GAP) {
    const part = (time - track[i]) / (next - track[i] || 1);
    x += (track[i + 4] - x) * part;
    y += (track[i + 5] - y) * part;
    return { x, y, old: false };
  }
  return { x, y, old: time - track[i] > GAP };
}

/** The center of the current zone is not recorded. While it shrinks, it moves to the next one. */
function withCenters(zones) {
  let next, from, start;
  return zones.map((zone) => {
    if (!next || next.x !== zone.x || next.y !== zone.y || next.nextRadius !== zone.nextRadius) {
      [from, next, start] = [next, zone, zone.radius];
    }
    if (!from) return { ...zone, center: null };
    const part = start > zone.nextRadius ? Math.min(1, Math.max(0, (start - zone.radius) / (start - zone.nextRadius))) : 0;
    return { ...zone, center: { x: from.x + (zone.x - from.x) * part, y: from.y + (zone.y - from.y) * part } };
  });
}

/** Adds the lines of a track, without those across a gap. */
function trace(path, track, step, until = Infinity) {
  let last = -Infinity;
  for (let i = 0; i < track.length && track[i] <= until; i += step * 3) {
    if (track[i] - last > Math.max(GAP, step)) path.moveTo(track[i + 1], track[i + 2]);
    else path.lineTo(track[i + 1], track[i + 2]);
    last = track[i];
  }
}

export class MatchMap {
  constructor(canvas, onPick) {
    this.canvas = canvas;
    this.context = canvas.getContext("2d");
    this.onPick = onPick;
    this.onMove = () => {};
    this.pointers = new Map();
    this.layer = document.createElement("canvas");
    this.#listen();
    new ResizeObserver(() => this.#resize()).observe(canvas);
    matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => this.draw());
  }

  load(match) {
    this.match = match;
    this.zones = withCenters(match.zones);
    this.turns = 0;
    this.time = 0;
    this.team = new Set();
    this.chosen = null;
    this.follow = false;
    // Eliminated and downed over time, for each player.
    this.states = match.players.map(() => []);
    for (const { time, kind, player } of match.feed) this.states[player]?.push([time, kind]);

    const count = match.tracks.reduce((sum, track) => sum + track.length / 3, 0);
    this.trails = new Path2D();
    this.trailView = "";
    const step = Math.max(1, Math.ceil(count / 15000));
    for (const track of match.tracks) trace(this.trails, track, step);
    this.reset();
  }

  /** Shows the area with nearly all positions. The first ones of a match can be far away, before the start. */
  reset() {
    const xs = [], ys = [];
    const begin = this.match.length > 300 ? this.match.length * 0.1 : 0;
    for (const track of this.match.tracks) {
      for (let i = 0; i < track.length; i += 30) {
        if (track[i] < begin) continue;
        xs.push(track[i + 1]);
        ys.push(track[i + 2]);
      }
    }
    const range = (values) => {
      values.sort((a, b) => a - b);
      const at = (part) => values[Math.round((values.length - 1) * part)] ?? 0;
      return [at(0.02), at(0.98)];
    };
    const [left, right] = range(xs), [top, bottom] = range(ys);
    this.center = { x: (left + right) / 2, y: (top + bottom) / 2 };
    this.size = { x: Math.max(100, right - left) * 1.15, y: Math.max(100, bottom - top) * 1.15 };
    this.follow = false;
    this.#fit();
    this.onMove();
  }

  turn() {
    this.turns = (this.turns + 1) % 4;
    this.draw();
  }

  zoom(factor, [x, y] = [this.width / 2, this.height / 2]) {
    const before = this.#toWorld(x, y);
    this.scale = Math.min(20, Math.max(0.02, this.scale * factor));
    const after = this.#toWorld(x, y);
    if (!this.follow) {
      this.center.x += before.x - after.x;
      this.center.y += before.y - after.y;
    }
    this.draw();
  }

  /** The state of a player: `Eliminated`, `Downed` or undefined. */
  stateOf(player) {
    let state;
    for (const [time, kind] of this.states[player]) {
      if (time > this.time) break;
      state = kind === "Revived" ? undefined : kind;
    }
    return state;
  }

  zoneAt(time) {
    let found = null;
    for (const zone of this.zones) {
      if (zone.time > time) break;
      found = zone;
    }
    return found;
  }

  draw() {
    if (!this.match || !this.width) return;
    const { context, width, height, match } = this;
    const style = getComputedStyle(document.documentElement);
    const color = (name) => style.getPropertyValue(`--${name}`);
    const ratio = this.canvas.width / width;

    const places = match.tracks.map((track, player) => {
      const state = this.stateOf(player);
      return state === "Eliminated" ? null : { ...positionAt(track, this.time), player, state };
    }).filter((place) => place?.x !== undefined);
    if (this.follow) {
      const group = places.filter(({ player }) => player === this.chosen);
      const targets = group.length ? group : places.filter(({ player }) => this.team.has(player));
      if (targets.length) {
        this.center = {
          x: targets.reduce((sum, { x }) => sum + x, 0) / targets.length,
          y: targets.reduce((sum, { y }) => sum + y, 0) / targets.length,
        };
      }
    }

    context.setTransform(ratio, 0, 0, ratio, 0, 0);
    context.clearRect(0, 0, width, height);
    this.#grid(color("grid"));

    // The paths are in metres. The transform turns them into pixels.
    const [cos, sin] = this.#direction();
    const world = (target) => {
      const s = this.scale * ratio, { x, y } = this.center;
      target.setTransform(cos * s, sin * s, -sin * s, cos * s,
        (width / 2) * ratio - (cos * x - sin * y) * s, (height / 2) * ratio - (sin * x + cos * y) * s);
    };
    const pixel = 1 / this.scale;
    // The trails take the longest to draw, so they stay as they are until the view changes.
    const view = [this.scale, this.center.x, this.center.y, this.turns, width, height, ratio, color("trail")].join();
    if (this.trailView !== view) {
      this.trailView = view;
      [this.layer.width, this.layer.height] = [this.canvas.width, this.canvas.height];
      const layer = this.layer.getContext("2d");
      world(layer);
      layer.strokeStyle = color("trail");
      layer.globalAlpha = 0.45;
      layer.lineWidth = pixel;
      layer.stroke(this.trails);
    }
    context.setTransform(1, 0, 0, 1, 0, 0);
    context.drawImage(this.layer, 0, 0);
    context.save();
    world(context);
    context.lineJoin = "round";

    const zone = this.zoneAt(this.time);
    if (zone?.center) {
      const storm = new Path2D(), far = 1e5;
      storm.rect(-far, -far, 2 * far, 2 * far);
      storm.arc(zone.center.x, zone.center.y, zone.radius, 0, 2 * Math.PI);
      context.fillStyle = color("storm");
      context.globalAlpha = 0.16;
      context.fill(storm, "evenodd");
      context.globalAlpha = 1;
      context.strokeStyle = color("storm");
      context.lineWidth = 2.5 * pixel;
      context.beginPath();
      context.arc(zone.center.x, zone.center.y, zone.radius, 0, 2 * Math.PI);
      context.stroke();
    }
    if (zone && zone.nextRadius > 0) {
      context.strokeStyle = color("ink");
      context.lineWidth = 1.5 * pixel;
      context.setLineDash([7 * pixel, 5 * pixel]);
      context.beginPath();
      context.arc(zone.x, zone.y, zone.nextRadius, 0, 2 * Math.PI);
      context.stroke();
      context.setLineDash([]);
    }
    for (const player of this.team) {
      const track = match.tracks[player], path = new Path2D();
      trace(path, track, Math.max(1, Math.ceil(track.length / 3 / 4000)), this.time);
      context.strokeStyle = color(player === this.chosen ? "chosen" : "team");
      context.lineWidth = (player === this.chosen ? 2.5 : 1.8) * pixel;
      context.stroke(path);
    }
    context.restore();

    context.setTransform(ratio, 0, 0, ratio, 0, 0);
    // Eliminations of the last seconds.
    for (const { time, kind, x, y } of match.feed) {
      if (kind !== "Eliminated" || x === null || time > this.time || this.time - time > 15) continue;
      const [cx, cy] = this.#toScreen(x, y);
      context.strokeStyle = color("bad");
      context.lineWidth = 2;
      context.globalAlpha = 1 - (this.time - time) / 18;
      context.beginPath();
      context.moveTo(cx - 5, cy - 5); context.lineTo(cx + 5, cy + 5);
      context.moveTo(cx + 5, cy - 5); context.lineTo(cx - 5, cy + 5);
      context.stroke();
    }
    context.globalAlpha = 1;

    this.dots = places.map((place) => ({ ...place, at: this.#toScreen(place.x, place.y) }))
      .filter(({ at: [x, y] }) => x > -20 && y > -20 && x < width + 20 && y < height + 20);
    const rank = ({ player }) => (player === this.chosen ? 2 : this.team.has(player) ? 1 : 0);
    this.dots.sort((a, b) => rank(a) - rank(b));
    for (const dot of this.dots) {
      const [x, y] = dot.at, importance = rank(dot);
      context.globalAlpha = dot.old ? 0.35 : 1;
      context.fillStyle = color(["dot", "team", "chosen"][importance]);
      context.strokeStyle = color("map");
      context.lineWidth = 1.5;
      context.beginPath();
      context.arc(x, y, [4.5, 6, 7.5][importance], 0, 2 * Math.PI);
      context.fill();
      context.stroke();
    }
    context.globalAlpha = 1;
    // Names of the chosen players, and of all if there are only a few.
    context.font = `600 13px "Avenir Next", system-ui, sans-serif`;
    context.textBaseline = "middle";
    context.lineJoin = "round";
    for (const dot of this.dots) {
      if (!rank(dot) && this.dots.length > 12) continue;
      const [x, y] = dot.at, name = (match.players[dot.player].name ?? "Unnamed").slice(0, 32);
      context.strokeStyle = color("map");
      context.lineWidth = 4;
      context.strokeText(name, x + 12, y);
      context.fillStyle = color("ink");
      context.fillText(name, x + 12, y);
    }
  }

  #grid(color) {
    const { context, width, height } = this;
    const step = this.gridStep;
    const corners = [[0, 0], [width, 0], [0, height], [width, height]].map(([x, y]) => this.#toWorld(x, y));
    context.strokeStyle = color;
    context.lineWidth = 1;
    context.beginPath();
    for (const axis of ["x", "y"]) {
      const other = axis === "x" ? "y" : "x";
      const values = corners.map((c) => c[axis]), others = corners.map((c) => c[other]);
      for (let v = Math.ceil(Math.min(...values) / step) * step; v < Math.max(...values); v += step) {
        const ends = [Math.min(...others), Math.max(...others)].map((o) => (axis === "x" ? this.#toScreen(v, o) : this.#toScreen(o, v)));
        context.moveTo(...ends[0]);
        context.lineTo(...ends[1]);
      }
    }
    context.stroke();
  }

  /** A round distance in metres that is between 60 and 150 pixels long. */
  get gridStep() {
    const least = 60 / this.scale, power = 10 ** Math.floor(Math.log10(least));
    return [1, 2, 5, 10].map((n) => n * power).find((n) => n >= least);
  }

  #direction() {
    return [[1, 0], [0, 1], [-1, 0], [0, -1]][this.turns];
  }

  #toScreen(x, y) {
    const [cos, sin] = this.#direction();
    const dx = (x - this.center.x) * this.scale, dy = (y - this.center.y) * this.scale;
    return [this.width / 2 + cos * dx - sin * dy, this.height / 2 + sin * dx + cos * dy];
  }

  #toWorld(sx, sy) {
    const [cos, sin] = this.#direction();
    const dx = (sx - this.width / 2) / this.scale, dy = (sy - this.height / 2) / this.scale;
    return { x: this.center.x + cos * dx + sin * dy, y: this.center.y - sin * dx + cos * dy };
  }

  #resize() {
    const { clientWidth, clientHeight } = this.canvas;
    if (!clientWidth) return;
    const first = !this.width;
    [this.width, this.height] = [clientWidth, clientHeight];
    const ratio = Math.min(2, devicePixelRatio || 1);
    [this.canvas.width, this.canvas.height] = [clientWidth * ratio, clientHeight * ratio];
    if (first) this.#fit(); else this.draw();
  }

  #fit() {
    if (!this.width || !this.size) return;
    const [w, h] = this.turns % 2 ? [this.size.y, this.size.x] : [this.size.x, this.size.y];
    this.scale = Math.min(this.width / w, this.height / h);
    this.draw();
  }

  /** Moves the view by pixels. */
  #pan(dx, dy) {
    const a = this.#toWorld(0, 0), b = this.#toWorld(dx, dy);
    this.center.x -= b.x - a.x;
    this.center.y -= b.y - a.y;
    if (this.follow) {
      this.follow = false;
      this.onMove();
    }
    this.draw();
  }

  #listen() {
    const { canvas, pointers } = this;
    const at = (event) => {
      const box = canvas.getBoundingClientRect();
      return [event.clientX - box.left, event.clientY - box.top];
    };
    let moved = 0;
    canvas.addEventListener("pointerdown", (event) => {
      canvas.setPointerCapture(event.pointerId);
      if (!pointers.size) moved = 0;
      pointers.set(event.pointerId, at(event));
    });
    canvas.addEventListener("pointermove", (event) => {
      const before = pointers.get(event.pointerId);
      if (!before || !this.match) return;
      const now = at(event), [dx, dy] = [now[0] - before[0], now[1] - before[1]];
      moved += Math.abs(dx) + Math.abs(dy);
      if (pointers.size === 2) {
        const other = [...pointers].find(([id]) => id !== event.pointerId)[1];
        const length = (p) => Math.hypot(p[0] - other[0], p[1] - other[1]) || 1;
        this.zoom(length(now) / length(before), other);
      } else if (moved > 5) this.#pan(dx, dy);
      pointers.set(event.pointerId, now);
    });
    canvas.addEventListener("pointerup", (event) => {
      if (pointers.delete(event.pointerId) && moved <= 5 && !pointers.size) this.#pick(at(event));
    });
    canvas.addEventListener("pointercancel", (event) => pointers.delete(event.pointerId));
    canvas.addEventListener("wheel", (event) => {
      event.preventDefault();
      if (this.match) this.zoom(Math.exp(-Math.max(-60, Math.min(60, event.deltaY)) * 0.006), at(event));
    }, { passive: false });
    canvas.addEventListener("keydown", (event) => {
      const step = { ArrowLeft: [60, 0], ArrowRight: [-60, 0], ArrowUp: [0, 60], ArrowDown: [0, -60] }[event.key];
      if (step) this.#pan(...step);
      else if (event.key === "+" || event.key === "=") this.zoom(1.4);
      else if (event.key === "-") this.zoom(1 / 1.4);
      else return;
      event.preventDefault();
    });
  }

  #pick([x, y]) {
    let best = null, least = CLICK;
    for (const { at, player } of this.dots ?? []) {
      const distance = Math.hypot(at[0] - x, at[1] - y);
      if (distance <= least) [best, least] = [player, distance];
    }
    if (best !== null) this.onPick(best);
  }
}
