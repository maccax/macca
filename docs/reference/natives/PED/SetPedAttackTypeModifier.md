---
name: SetPedAttackTypeModifier
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedAttackTypeModifier

Sets the ped's attack multiplier for one damage type.

```lua
SetPedAttackTypeModifier(ped: Ped, damageType: integer, multiplier: number): void
```

## Parameters

- `ped` (Ped): Ped in the world.
- `damageType` (integer): Damage type from 0 to 18, 17 observed.
- `multiplier` (number): Floating-point multiplier, zero and one observed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedAttackTypeModifier(PlayerPedId(), 0, 1.0)
```
