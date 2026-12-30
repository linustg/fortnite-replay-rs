"""The parts of ``Replay.play`` that are the same for all types."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any, Literal, NamedTuple

from ._types import Rotator, Vector

__all__ = [
    "ActorClosed",
    "ActorOpened",
    "ArrayItem",
    "ExternalData",
    "FunctionCall",
    "Movement",
    "ObjectRef",
    "ObjectUpdate",
    "UnknownCall",
    "UnknownObject",
    "Update",
]


class ObjectRef(NamedTuple):
    """A reference to another object. It is false if the server sent that there is none."""

    id: int
    """Network id. If the object is an actor, its updates have this id as ``actor``."""
    name: str | None
    """Known for parts of the game, such as items, but usually not for objects that were created in the match."""

    def __bool__(self) -> bool:
        return self.id != 0


@dataclass(slots=True)
class Movement:
    location: Vector
    rotation: Rotator
    velocity: Vector
    """Centimetres per second."""
    angular_velocity: Vector | None
    acceleration: Vector | None


class _Fields:
    """An object whose ``__dict__`` only contains what was sent. The rest comes from the class, as None."""

    def __repr__(self) -> str:
        fields = ", ".join(f"{name}={value!r}" for name, value in vars(self).items())
        return f"{type(self).__name__}({fields})"

    def __eq__(self, other: object) -> bool:
        if type(self) is not type(other):
            return NotImplemented
        return vars(self) == vars(other)

    __hash__ = None  # type: ignore[assignment]


class ArrayItem(_Fields):
    """An element of an array."""

    id: int
    unknown: dict[str, bytes]
    """Like in ``ObjectUpdate``."""


class Update(_Fields):
    """Something that happened in the match."""

    time: float
    """Seconds since the start of the recording."""
    actor: int
    """Network id of the object in the world that this is about."""


class ObjectUpdate(Update):
    """Properties of an object changed. Only these are set, all others are None."""

    class_name: str
    """Path of the class. This can be a component of the actor, for example an ability system."""
    unknown: dict[str, bytes]
    """What was sent but has no field here, with the name from Fortnite and the undecoded value.

    Values start at the first bit. The unused bits of the last byte are zero.
    """


class FunctionCall(Update):
    """The server called a function. Arguments with their default value are not sent and None."""

    class_name: str
    """Path of the class that has the function."""
    function_name: str
    unknown: dict[str, bytes]
    """Arguments that have no field here, like in ``ObjectUpdate``."""


class UnknownObject(ObjectUpdate):
    """An object of any other class. ``class_name`` tells which."""


class UnknownCall(FunctionCall):
    """A call of any other function. ``function_name`` tells which."""


class ActorOpened(Update):
    """An actor appeared, either because it was created or because it came close enough to be recorded."""

    class_name: str
    """Path of the class, or of the object itself if it is a part of the map."""
    archetype: ObjectRef
    """The template that the actor was created from. False for parts of the map."""
    location: Vector | None = None
    rotation: Rotator | None = None


class ActorClosed(Update):
    """An actor is gone, or there are no more updates for now. Its id can come back in the second case."""

    class_name: str
    """Like in ``ActorOpened``."""
    reason: Literal["Destroyed", "Dormancy", "LevelUnloaded", "Relevancy", "TearOff", "Unknown"]
    """After ``Dormancy`` and ``Relevancy`` the actor still exists."""


class ExternalData(Update):
    """Extra data for an actor. Fortnite has the names of players there, and the movement before version 6.00."""

    data: bytes


_ids: dict[type, frozenset[int]] = {}


def type_ids(types: tuple[Any, ...]) -> list[int] | None:
    """Turns classes into the numbers that the Rust code has for them. None means all."""
    if not types:
        return None
    if not _ids:
        from . import _native

        for id, cls in enumerate(_native.update_types()):
            for base in cls.__mro__:
                _ids[base] = _ids.get(base, frozenset()) | {id}
        del _ids[object], _ids[_Fields]
    ids: set[int] = set()
    for cls in types:
        try:
            ids |= _ids[cls]
        except (KeyError, TypeError):
            raise TypeError(f"expected types such as fortnite_replay.Inventory, not {cls!r}") from None
    return sorted(ids)
