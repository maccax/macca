---
name: SetAiMeleeWeaponDamageModifier
kind: native
category: PED
status: stable
confidence: strong
---

# SetAiMeleeWeaponDamageModifier

Sets the AI melee weapon damage multiplier.

```lua
SetAiMeleeWeaponDamageModifier(multiplier: number): void
```

## Parameters

- `multiplier` (number): Scaling factor for the quantity named by this function. 1 represents unit scale.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAiMeleeWeaponDamageModifier(1.0)
```

See also: ResetAiMeleeWeaponDamageModifier
