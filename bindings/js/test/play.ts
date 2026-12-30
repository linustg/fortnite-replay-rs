// Only compiled, to check that the types of `play` work as intended. The compiler also fails if
// there is no error after one of the `@ts-expect-error` comments.
import { readFile } from "node:fs/promises";
import {
  type AnyUpdate, DamageCue, FunctionCall, Inventory, type InventoryItem, type ObjectRef, ObjectUpdate, type Playback,
  PlayerPawn, PlayerState, Replay, ReplayError, type Vector,
} from "../index.js";
import { FortPlayerPetRepState } from "../classes.js";

/** Fails to compile unless both types are the same. */
type Same<A, B> = (<T>() => T extends A ? 1 : 2) extends <T>() => T extends B ? 1 : 2 ? true : false;
function assertSame<A, B>(_: Same<A, B>): void {}

const replay = await Replay.parse(await readFile("match.replay"));

for (const update of replay.play(Inventory, PlayerState)) {
  assertSame<typeof update, Inventory | PlayerState>(true);
  const time: number = update.time;
  switch (update.kind) {
    case "Inventory":
      assertSame<typeof update.items, InventoryItem[] | undefined>(true);
      assertSame<typeof update.owner, ObjectRef | null | undefined>(true);
      // @ts-expect-error: a typo
      update.itmes;
      // @ts-expect-error: this belongs to a different type
      update.kills;
      break;
    case "PlayerState":
      assertSame<typeof update.kills, number | undefined>(true);
      break;
    // @ts-expect-error: nobody asked for this type
    case "Weapon":
      break;
    default:
      assertSame<typeof update, never>(true);
  }
}

for (const update of replay.play()) {
  assertSame<typeof update, AnyUpdate>(true);
  if (update.kind === "PlayerPawn") {
    assertSame<typeof update.playerState, ObjectRef | null | undefined>(true);
    const location: Vector | undefined = update.movement?.location;
  } else if (update.kind === "FortPlayerPetRepState") {
    assertSame<typeof update.PetItemDef, ObjectRef | null | undefined>(true);
  }
}

const damage: Playback<DamageCue> = replay.play(DamageCue);
const failed: number = damage.stats.failedChunks;
const pet: string | undefined = replay.play(FortPlayerPetRepState).next().value?.kind;

for (const call of replay.play(FunctionCall)) {
  const name: string = call.functionName;
  // @ts-expect-error: only objects have this kind
  if (call.kind === "Inventory") break;
}
for (const update of replay.play(ObjectUpdate)) {
  // @ts-expect-error: only calls have this
  update.functionName;
}

for (const update of replay.play(PlayerPawn)) {
  // @ts-expect-error: it may not have been sent
  update.playerState.id;
}

// @ts-expect-error: a string is not a type
replay.play("Inventory");
// @ts-expect-error: neither is another class
replay.play(ReplayError);
// @ts-expect-error: a typo
import { Invntory } from "../index.js";
