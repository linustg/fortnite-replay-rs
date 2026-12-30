"""Parser for Fortnite ``.replay`` files."""

from __future__ import annotations

import os
from typing import Any, TypeVar, Union, overload

from . import _native, _play, _types, _updates
from ._native import Playback, ReplayError
from ._play import *  # noqa: F403
from ._types import *  # noqa: F403
from ._updates import *  # noqa: F403

_T = TypeVar("_T", bound=_play.Update)


class Replay:
    """A parsed replay. Creating it reads the header and events, which is fast.

    Raises ``ReplayError`` (a ``ValueError``) if the data is not a readable replay.
    """

    __slots__ = ("_data", "info", "header", "events", "is_truncated")

    info: _types.ReplayInfo
    header: _types.Header
    events: list[_types.Event]
    is_truncated: bool
    """True if the file ends in the middle of a chunk. Everything before that was still parsed."""

    def __init__(self, data: Union[bytes, bytearray, memoryview]) -> None:
        self._data = bytes(memoryview(data))
        self.info, self.header, self.events, self.is_truncated = _native.parse(self._data)

    @classmethod
    def open(cls, path: Union[str, os.PathLike[str]]) -> Replay:
        """Reads a replay from a file."""
        with open(path, "rb") as file:
            return cls(file.read())

    def match_data(self) -> _types.MatchData:
        """Decodes the network stream: players, positions, kill feed, damage and storm.

        Every call decodes it again, so keep the result.
        """
        return _native.match_data(self._data)

    @overload
    def play(self) -> Playback[_play.Update]: ...
    @overload
    def play(self, type: type[_T], /, *types: type[_T]) -> Playback[_T]: ...
    def play(self, *types: type[Any]) -> Playback[Any]:
        """Goes through the network stream and returns every update of the given types, in order.

        Without types it returns all updates. ``FunctionCall`` and ``ObjectUpdate`` stand for all
        types that are based on them. ``fortnite_replay.classes`` has more types.

        The replay is read while iterating. Every call starts from the beginning.
        """
        return _native.play(self._data, _play.type_ids(types))

    def __repr__(self) -> str:
        return f"<Replay {self.header.branch!r}, {len(self.events)} events>"


__all__ = [
    "Playback",
    "Replay",
    "ReplayError",
    *_play.__all__,
    *_updates.__all__,
    *(name for name, value in vars(_types).items() if getattr(value, "__module__", None) == _types.__name__),
]
