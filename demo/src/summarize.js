/**
 * Keeps what the page shows, in metres and in a form that is quick to send and to draw. The tracks
 * have three numbers for each position: time, x and y.
 */
export function summarize(replay, data) {
  const tracks = data.players.map(({ positions }) => {
    const track = new Float32Array(positions.length * 3);
    positions.forEach(({ time, location }, i) => track.set([time, location.x / 100, location.y / 100], i * 3));
    return track;
  });
  const feed = data.killFeed.map(({ time, kind, player, by, distance, location, tags }) => ({
    time, kind, player, by,
    distance: distance && distance / 100,
    x: location && location.x / 100,
    y: location && location.y / 100,
    left: tags.includes("DeathCause.LoggedOut"),
  }));
  const zones = data.safeZones.map(({ time, radius, nextRadius, nextCenter }) => ({
    time, radius: radius / 100, nextRadius: nextRadius / 100, x: nextCenter.x / 100, y: nextCenter.y / 100,
  }));
  const last = tracks.reduce((time, track) => Math.max(time, track.at(-3) ?? 0), feed.at(-1)?.time ?? 0);
  const { failedChunks, failedPackets } = data.stats;
  return {
    // As in the name of the build. The numbers alone would turn 6.01 into 6.1.
    version: replay.header.branch.match(/Release-([\d.]+)/)?.[1] ?? null,
    // Server replays can have a placeholder as length.
    length: last || replay.info.lengthMs / 1000,
    recordedBy: data.recordedBy,
    eliminationEvents: replay.events.filter((e) => e.type === "Elimination" && !e.data.knocked).length,
    incomplete: replay.isTruncated || failedChunks > 0 || failedPackets > 0,
    players: data.players.map(({ name, team, placement, kills, platform, isBot }) => ({ name, team, placement, kills, platform, isBot })),
    feed, zones, tracks,
  };
}
