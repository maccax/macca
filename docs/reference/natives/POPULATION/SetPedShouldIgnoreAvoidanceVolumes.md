---
name: SetPedShouldIgnoreAvoidanceVolumes
kind: native
category: POPULATION
status: stable
confidence: strong
---

# SetPedShouldIgnoreAvoidanceVolumes

Sets how the ped responds to avoidance volumes. Out-of-range modes are ignored.

```lua
SetPedShouldIgnoreAvoidanceVolumes(ped: Ped, avoidanceMode: integer): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `avoidanceMode` (integer): Mode 0, 1 or 2. The effect of each mode is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedShouldIgnoreAvoidanceVolumes(PlayerPedId(), 0)
```

See also: RemoveAmbientAvoidanceRestriction, AddAmbientAvoidanceRestriction
