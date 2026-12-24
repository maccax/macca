---
name: SetPedCombatMovement
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedCombatMovement

Selects the ped's combat movement mode.

```lua
SetPedCombatMovement(ped: Ped, movementMode: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `movementMode` (integer): Combat movement policy identifier. Observed values include 1, 2.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedCombatMovement(PlayerPedId(), 1)
```

See also: GetPedCombatMovement
