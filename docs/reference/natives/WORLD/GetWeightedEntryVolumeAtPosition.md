---
name: GetWeightedEntryVolumeAtPosition
kind: native
category: WORLD
status: experimental
confidence: strong
---

# GetWeightedEntryVolumeAtPosition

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
