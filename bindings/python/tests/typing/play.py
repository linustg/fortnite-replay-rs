"""Only checked by Pyright. An ignore comment that is not needed is an error, so the mistakes must be found."""

from fortnite_replay import (
    DamageCue,
    Inventory,
    InventoryItem,
    ObjectRef,
    Playback,
    PlayerPawn,
    PlayerState,
    Replay,
    Update,
    Vector,
    classes,
)
from typing_extensions import assert_never, assert_type

replay = Replay.open("match.replay")

for update in replay.play(Inventory, PlayerState):
    assert_type(update, Inventory | PlayerState)
    match update:
        case Inventory():
            print(update.time, update.owner, update.items)
            assert_type(update.items, list[InventoryItem] | None)
            update.itmes  # pyright: ignore[reportAttributeAccessIssue, reportUnknownMemberType]
            update.kills  # pyright: ignore[reportAttributeAccessIssue, reportUnknownMemberType]
        case PlayerState(kills=int(kills)):
            assert_type(kills, int)
        case PlayerState():
            assert_type(update.unique_id, str | None)
        case _:
            assert_never(update)

for update in replay.play():
    assert_type(update, Update)
    if isinstance(update, PlayerPawn):
        assert_type(update.player_state, ObjectRef | None)
        if update.movement:
            assert_type(update.movement.location, Vector)
    elif isinstance(update, classes.FortPlayerPetRepState):
        assert_type(update.PetItemDef, ObjectRef | None)

only_damage: Playback[DamageCue] = replay.play(DamageCue)
assert_type(only_damage.stats.failed_chunks, int)

for update in replay.play(PlayerPawn):
    update.player_state.id  # pyright: ignore[reportOptionalMemberAccess]

replay.play("Inventory")  # pyright: ignore[reportArgumentType]
replay.play(Vector)  # pyright: ignore[reportArgumentType]
from fortnite_replay import Invntory  # noqa: E402  # pyright: ignore[reportAttributeAccessIssue, reportUnknownVariableType, reportUnusedImport]
