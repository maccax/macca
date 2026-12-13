---
name: SetPedShouldIgnoreAvoidanceVolumes
kind: native
category: POPULATION
status: experimental
confidence: strong
---

# SetPedShouldIgnoreAvoidanceVolumes

Sets how the ped responds to avoidance volumes. Out-of-range modes are ignored.

```lua
SetPedShouldIgnoreAvoidanceVolumes(ped: Ped, avoidanceMode: integer): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `avoidanceMode` (integer): Mode 0, 1 or 2. The effect of each mode is unconfirmed.

## Returns

No return value.

## Notes

Client only.

See also: RemoveAmbientAvoidanceRestriction, AddAmbientAvoidanceRestriction
