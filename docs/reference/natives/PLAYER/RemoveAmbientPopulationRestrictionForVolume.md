---
name: RemoveAmbientPopulationRestrictionForVolume
kind: native
category: PLAYER
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: live volume ID
RemoveAmbientPopulationRestrictionForVolume(volumeId)
```
