---
name: SetSpecialAbilityModifiers
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetSpecialAbilityModifiers

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Updates up to three special ability modifiers and skips negative inputs.

```lua
SetSpecialAbilityModifiers(playerPed: Ped, abilitySlot: integer, modifiers: bytes[16]): void
```

## Parameters

- `playerPed` (Ped): Player character to check or change.
- `abilitySlot` (integer): Ability slot, either 0 or 1.
- `modifiers` (bytes[16]): Three consecutive four-byte floats. A negative value keeps that modifier unchanged.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetSpecialAbilityModifiers(playerPed, abilitySlot, modifiers)
```
