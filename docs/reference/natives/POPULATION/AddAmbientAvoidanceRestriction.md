---
name: AddAmbientAvoidanceRestriction
kind: native
category: POPULATION
status: stable
confidence: verified
---

# AddAmbientAvoidanceRestriction

Adds an ambient avoidance restriction to a volume using two population masks and optional filters.

```lua
AddAmbientAvoidanceRestriction(volumeId: integer, includeFlags: uint32, excludeFlags: uint32, restrictionKey: integer, firstFilter: integer, secondFilter: integer, restrictionMode: integer): void
```

## Parameters

- `volumeId` (integer): Existing volume identifier for the population restriction.
- `includeFlags` (uint32): Population inclusion mask. Only the low 29 bits are retained.
- `excludeFlags` (uint32): Population exclusion mask. Only the low 29 bits are retained.
- `restrictionKey` (integer): Optional restriction lookup key. Zero omits the lookup. The key list is not confirmed yet.
- `firstFilter` (integer): Filter value passed to a separate population restriction filter. The accepted values are not confirmed yet.
- `secondFilter` (integer): Filter value passed to a separate population restriction filter. The accepted values are not confirmed yet.
- `restrictionMode` (integer): Mode used to create the restriction entry. Zero occurs. Other modes are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
AddAmbientAvoidanceRestriction(zone, 0, 0, 0, 0, 0, 0)
```

See also: RemoveAmbientAvoidanceRestriction, SetPedShouldIgnoreAvoidanceVolumes
