---
name: CanPedInCombatSeeTarget
kind: native
category: PED
status: experimental
confidence: strong
---

# CanPedInCombatSeeTarget

Checks whether a ped in combat can see its target.

```lua
CanPedInCombatSeeTarget(ped: Ped, targetPed: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `targetPed` (Ped): Other ped involved in the operation.

## Returns

true if a ped in combat can see its target, otherwise false.

## Notes

Client only.

See also: RemoveTarget, RegisterTarget
