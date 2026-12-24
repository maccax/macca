---
name: SetCombatFloat
kind: native
category: PED
status: stable
confidence: verified
---

# SetCombatFloat

Writes one floating-point combat parameter on the ped.

```lua
SetCombatFloat(ped: Ped, combatIndex: uint32, combatValue: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `combatIndex` (uint32): Combat parameter index, 0 through 84 inclusive. Observed values include 30, 48, 49, 50, 51, 74.
- `combatValue` (number): New value for this parameter. The unit depends on combatIndex. Observed values include 0.1, -1, 40, 30.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetCombatFloat(PlayerPedId(), 30, 0.1)
```

See also: GetCombatFloat
