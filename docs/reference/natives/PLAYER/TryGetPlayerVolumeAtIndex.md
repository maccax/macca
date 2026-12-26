---
name: TryGetPlayerVolumeAtIndex
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# TryGetPlayerVolumeAtIndex

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads data for a volume registered to the local player if the slot holds a valid entry.

```lua
TryGetPlayerVolumeAtIndex(volumeIndex: uint32): (boolean, bytes[16])
```

## Parameters

- `volumeIndex` (uint32): Local volume index from 0 to 9.

## Returns

- `result` (boolean): Reads data for a volume registered to the local player if the slot holds a valid entry.
- `volumeOut` (bytes[16]): Sixteen-byte record starting with the volume ID.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeIndex: local volume index from 0 to 9
print(TryGetPlayerVolumeAtIndex(volumeIndex))
```
