---
name: GetWeightedEntryVolumeAtPosition
kind: native
category: WORLD
status: experimental
confidence: strong
---

# GetWeightedEntryVolumeAtPosition

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the volume ID found at this position for weighted entry selection, or zero if none matches.

```lua
GetWeightedEntryVolumeAtPosition(position: vector3): uint32
```

## Parameters

- `position` (vector3): World position on all three axes.

## Returns

Returns the volume ID found at this position for weighted entry selection, or zero if none matches.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetWeightedEntryVolumeAtPosition(GetEntityCoords(PlayerPedId())))
```
