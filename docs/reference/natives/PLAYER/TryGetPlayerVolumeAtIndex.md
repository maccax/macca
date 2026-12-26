---
name: TryGetPlayerVolumeAtIndex
kind: native
category: PLAYER
status: stable
confidence: strong
---

# TryGetPlayerVolumeAtIndex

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, volumeOut = TryGetPlayerVolumeAtIndex(0)
print(result, volumeOut)
```
