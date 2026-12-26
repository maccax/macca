---
name: AddDatedWorldStateEntry
kind: native
category: INTERIOR
status: experimental
confidence: strong
---

# AddDatedWorldStateEntry

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Appends a dated entry for a world key. The computed time is clamped at zero if the offset exceeds the clock. The last two arguments replace the association list, skipping zero keys.

```lua
AddDatedWorldStateEntry(worldOwner: Hash, worldPointKey: Hash, worldLookback: number, worldPayload: bytes[16], worldFirst: integer, worldSecond: integer, worldThird: integer, worldHead: integer, worldLinkA: Hash, worldLinkB: Hash): void
```

## Parameters

- `worldOwner` (Hash): Nonzero key shared by both world state registries.
- `worldPointKey` (Hash): Second word of the new timestamped entry.
- `worldLookback` (number): Offset in game hours. The product by 3,600 is truncated to whole seconds before subtraction.
- `worldPayload` (bytes[16]): Initial block copied only for the first entry in a series.
- `worldFirst` (integer): First integer of the initial configuration.
- `worldSecond` (integer): Second integer of the initial configuration.
- `worldThird` (integer): Third integer of the initial configuration.
- `worldHead` (integer): Integer placed at the start of the configuration on first registration.
- `worldLinkA` (Hash): First related key. Zero is skipped.
- `worldLinkB` (Hash): Second related key. Zero is skipped.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AddDatedWorldStateEntry(worldOwner, worldPointKey, worldLookback, worldPayload, worldFirst, worldSecond, worldThird, worldHead, worldLinkA, worldLinkB)
```
