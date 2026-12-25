---
name: SetPedAttackTypeModifier
kind: native
category: PED
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
-- damageType: damage type from 0 to 18, 17 observed
SetPedAttackTypeModifier(PlayerPedId(), damageType, 1.0)
```
