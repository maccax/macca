---
name: RegisterHatedTargetsInArea
kind: native
category: PED
status: experimental
confidence: probable
---

# RegisterHatedTargetsInArea

Registers hostile targets within a sphere for the ped.

```lua
RegisterHatedTargetsInArea(ped: Ped, position: vector3, radius: number, targetOption: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `position` (vector3): World coordinates of the point, in world distance units.
- `radius` (number): Radius measured from the supplied centre, in world distance units.
- `targetOption` (boolean): Additional target switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
