---
name: RemoveAmbientAvoidanceRestriction
kind: native
category: POPULATION
status: stable
confidence: verified
---

# RemoveAmbientAvoidanceRestriction

Removes the ambient population avoidance restriction associated with a volume.

```lua
RemoveAmbientAvoidanceRestriction(volumeId: integer): void
```

## Parameters

- `volumeId` (integer): Existing volume identifier for the population restriction.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
RemoveAmbientAvoidanceRestriction(zone)
```

See also: AddAmbientAvoidanceRestriction, SetPedShouldIgnoreAvoidanceVolumes
