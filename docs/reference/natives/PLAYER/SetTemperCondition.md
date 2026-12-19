---
name: SetTemperCondition
kind: native
category: PLAYER
status: stable
confidence: strong
---

# SetTemperCondition

Changes the protagonist's temper condition independently of the raw temper score.

```lua
SetTemperCondition(characterHash: Hash, temperCondition: integer): void
```

## Parameters

- `characterHash` (Hash): Protagonist name or hash. Use "jason" (0x257E5BAC) or "lucia" (0x2FE5AF54).
- `temperCondition` (integer): Temper condition. Known codes are 0 ordinary, 1 and 2 distressed variants, and 3 irredeemable.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetTemperCondition(characterHash, 0)
```

See also: GetTemperLevel, GetTemperCondition, GetTemperValue, SetTemperValue
