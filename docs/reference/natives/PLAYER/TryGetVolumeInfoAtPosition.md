---
name: TryGetVolumeInfoAtPosition
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# TryGetVolumeInfoAtPosition

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up a volume at a position for a category. The first word in the returned record identifies the volume.

```lua
TryGetVolumeInfoAtPosition(position: vector3, category: uint32): (boolean, bytes[16])
```

## Parameters

- `position` (vector3): World position on all three axes.
- `category` (uint32): Search category from 0 to 9.

## Returns

- `result` (boolean): Looks up a volume at a position for a category. The first word in the returned record identifies the volume.
- `info` (bytes[16]): Four-word record, read only on success.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- category: search category from 0 to 9
print(TryGetVolumeInfoAtPosition(GetEntityCoords(PlayerPedId()), category))
```
