---
name: RegisterHatedTargetsInArea
kind: native
category: PED
status: stable
confidence: strong
---

# RegisterHatedTargetsInArea

Registers hostile targets within a sphere for the ped.

```lua
RegisterHatedTargetsInArea(ped: Ped, position: vector3, radius: number, targetOption: boolean = false): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `position` (vector3): World coordinates of the point, in world distance units.
- `radius` (number): Radius measured from the supplied centre, in world distance units.
- `targetOption` (boolean): Additional target switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RegisterHatedTargetsInArea(PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0, true)
```

See also: DoesEntityExist, IsEntityAPed
