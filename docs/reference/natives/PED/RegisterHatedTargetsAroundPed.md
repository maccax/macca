---
name: RegisterHatedTargetsAroundPed
kind: native
category: PED
status: experimental
confidence: probable
---

# RegisterHatedTargetsAroundPed

Registers hostile targets near the ped.

```lua
RegisterHatedTargetsAroundPed(ped: Ped, radius: number, targetOption: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `radius` (number): Radius measured from the supplied centre, in world distance units.
- `targetOption` (boolean): Additional target switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
