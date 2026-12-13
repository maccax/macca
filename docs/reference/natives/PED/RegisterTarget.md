---
name: RegisterTarget
kind: native
category: PED
status: experimental
confidence: probable
---

# RegisterTarget

Registers another ped as a target.

```lua
RegisterTarget(ped: Ped, targetPed: Ped, targetOption: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `targetPed` (Ped): Other ped involved in the operation.
- `targetOption` (boolean): Additional target switch. The effect of each state is unresolved. Observed values include false.

## Returns

No return value.

## Notes

Experimental.

See also: CanPedInCombatSeeTarget, RemoveTarget
