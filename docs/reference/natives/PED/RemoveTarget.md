---
name: RemoveTarget
kind: native
category: PED
status: experimental
confidence: strong
---

# RemoveTarget

Removes a previously registered ped target.

```lua
RemoveTarget(ped: Ped, targetPed: Ped): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `targetPed` (Ped): Other ped involved in the operation.

## Returns

No return value.

## Notes

Client only.

See also: CanPedInCombatSeeTarget, RegisterTarget
