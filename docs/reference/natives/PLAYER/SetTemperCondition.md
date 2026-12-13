---
name: SetTemperCondition
kind: native
category: PLAYER
status: experimental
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

Client only.

See also: GetTemperLevel, GetTemperCondition, GetTemperValue, SetTemperValue
