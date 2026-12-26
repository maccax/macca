---
name: GetWeightedEntryVolumeAtPosition
kind: native
category: WORLD
status: stable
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

The volume ID for weighted selection at this position, or 0 if no volume matches.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetWeightedEntryVolumeAtPosition(GetEntityCoords(PlayerPedId())))
```
