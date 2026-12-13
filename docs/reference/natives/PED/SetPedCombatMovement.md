---
name: SetPedCombatMovement
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedCombatMovement

Selects the ped’s combat movement mode.

```lua
SetPedCombatMovement(ped: Ped, movementMode: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `movementMode` (integer): Combat movement policy identifier. Observed values include 1, 2.

## Returns

No return value.

## Notes

Client only.

See also: GetPedCombatMovement
