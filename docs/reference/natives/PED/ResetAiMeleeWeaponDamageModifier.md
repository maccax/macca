---
name: ResetAiMeleeWeaponDamageModifier
kind: native
category: PED
status: stable
confidence: strong
---

# ResetAiMeleeWeaponDamageModifier

Resets the AI melee weapon damage modifier.

```lua
ResetAiMeleeWeaponDamageModifier(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetAiMeleeWeaponDamageModifier()
```

See also: SetAiMeleeWeaponDamageModifier
