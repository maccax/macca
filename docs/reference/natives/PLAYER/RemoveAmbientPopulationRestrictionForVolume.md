---
name: RemoveAmbientPopulationRestrictionForVolume
kind: native
category: PLAYER
status: stable
confidence: strong
---

# RemoveAmbientPopulationRestrictionForVolume

Removes the active ambient population restriction from the specified volume.

```lua
RemoveAmbientPopulationRestrictionForVolume(volumeId: integer): void
```

## Parameters

- `volumeId` (integer): Live volume ID.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveAmbientPopulationRestrictionForVolume(0)
```
