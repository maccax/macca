---
name: GetPopulationVolumeAtPosition
kind: native
category: UNKNOWN
status: experimental
confidence: probable
---

# GetPopulationVolumeAtPosition

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up a population volume ID at a position and returns zero if none is found. Selection among overlapping volumes is not confirmed yet.

```lua
GetPopulationVolumeAtPosition(position: vector3): uint32
```

## Parameters

- `position` (vector3): World position on all three axes.

## Returns

Looks up a population volume ID at a position and returns zero if none is found. Selection among overlapping volumes is not confirmed yet.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetPopulationVolumeAtPosition(GetEntityCoords(PlayerPedId())))
```
