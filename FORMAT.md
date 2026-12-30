# Replay format

Everything is little-endian. A *string* is an `i32` length including the terminating zero, followed by that many bytes of UTF-8, or UTF-16 units if the length is negative. An *int packed* stores 7 bits per byte, lowest first; bit 0 of each byte tells whether another follows. An *int max(n)* reads bits only as long as the value could still stay below `n`. Bits are numbered from the least significant.

The version constants are in [`src/version.rs`](src/version.rs).

## Container

| Field | Type | If file version |
| --- | --- | --- |
| magic `0x1CA2E27F` | u32 | |
| file version | u32 | |
| custom versions | u32 count, (guid, u32) each | ≥ 7 |
| length in ms, network version, changelist | 3 × u32 | |
| name, padded with spaces | string | |
| is live | u32 | |
| time in 100 ns ticks since year 1 | i64 | ≥ 3 |
| is compressed | u32 | ≥ 2 |
| is encrypted, key | u32, u32 length + bytes | ≥ 6 |

Then chunks until the end of the file, each with a u32 type, u32 size and the data. Types: 0 header, 1 network data, 2 checkpoint, 3 event.

**Encryption** is AES-256 in ECB mode with PKCS#7 padding, using the key from above. It covers event payloads and network data, not the header.

**Compression** is Oodle. After decryption, network data starts with the decompressed and the compressed size as u32.

A network data chunk starts with its start time, end time and size (file version ≥ 4), and its size in memory (≥ 6).

For the header chunk (magic `0x2CF5A13D`) see `read_header` in [`src/container.rs`](src/container.rs). Important are the *engine network version*, which gates most of what follows, the flags, and the branch, which has the game version.

## Events

An event chunk has an id, group and metadata string, start and end time in ms, and a size with the encrypted payload.

| Group | Payload after a u32 version |
| --- | --- |
| `playerElim` | see below |
| `AthenaReplayBrowserEvents`, metadata `AthenaMatchStats` | accuracy f32, then 11 × u32, see `MatchStats` |
| same, metadata `AthenaMatchTeamStats` | placement, player count |
| `ZoneUpdate` | center vector, radius f32 |
| `ActorsPosition` | u32 count, aligned vectors |
| `CharacterSample…` | player id, u32 count, then per sample an aligned vector, u8 movement state, u16 seconds. Newer versions store several players with a leading count in one event |
| `Timecode` | i64 ticks |
| `PlayerStateEncryptionKey` | a 32 byte key, without version |

**Eliminations**, version 5 and up: u8, two transforms (rotation, location, scale) for victim and killer, two participants, u8 weapon type, u32 knocked. Version 10 has another u32, zero in all samples. A participant is `03` for an anonymous bot, `10` and a string for a named bot, or `11`, a length byte and the account id. Before version 5, participants are strings, and there is one transform or none.

**Aligned vectors** start with a u32 bit count. From engine version 23, three signed components follow, each padded to whole bytes. Before that, three u32 with an offset of 2^(bits+1).

## Network data

This is a recording of Unreal Engine's replication protocol. The chunks contain frames:

1. current level (u32), time (f32)
2. exports: names for the fields of classes, and for object ids
3. streamed levels
4. external data: length in bits, object id, bytes
5. packets, each with a u32 size of at most 2048, up to a size of 0

A **packet** is a bit stream whose end is marked by the last set bit. It has one or more **bunches**, which carry data for a channel. Big bunches are split into partial ones. Each channel belongs to one **actor**; the first bunch opens it and has the actor's id, archetype, location, rotation, scale and velocity.

**Object ids**: even ids are dynamic and spawned during the match, odd ids are part of the game's assets or the map.

The rest of a bunch are **content blocks**: two bits (has properties, is the actor itself), the component if it is not the actor, and an int packed length in bits. Inside:

- Properties: a checksum bit, then handle + 1, length in bits and value, up to a 0. All but the first are int packed. The handle is the index in the exported fields of the class. Types are not recorded.
- Then functions and custom properties: a handle as int max(number of fields in `<Class>_ClassNetCache`), a length and the data. Function arguments look like properties and are described by the export group `<Class>:<Function>`.

Only changes are sent. When a downed player gets eliminated by the player who downed them, the killer is not repeated.

### Details that differ from older descriptions

- **Fast arrays** begin with a bit from engine version 11. If it is *not* set, or in older versions, a checksum bit follows the id of each item. This does not depend on the property.
- **Rotation in `ReplicatedMovement`** uses bytes up to 39.40 and shorts in 43.11, without any version number for it. Only the correct one uses up all bits of the value.
- The replay's **player controller** has an extra byte after its spawn data, and in 43.11 another eight zero bytes.
- The **channel type** is only present in bunches that are reliable or open a channel, in all versions.

### Player names

They are in the external data of the player state: two bytes, a u8 that is 1 for obfuscated names, and a string. With `n` as the length of the name, the character at index `i` is stored reduced by `((n % 4 * 3 % 8 + 1 + i) * 3) % 8`. Before version 4.00, the string comes without the three bytes and is always obfuscated.

Other objects, such as vehicles, have external data in other formats.
