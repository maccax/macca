---
name: GetTemperCondition
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetTemperCondition

Reads a protagonist’s temper condition. Zero is the ordinary condition and also the fallback for a missing record.

```lua
GetTemperCondition(characterHash: Hash): integer
```

## Parameters

- `characterHash` (Hash): Protagonist name or hash. Use "jason" (0x257E5BAC) or "lucia" (0x2FE5AF54).

## Returns

Condition code: 0 for ordinary, 1 and 2 for distressed variants, 3 for irredeemable.

## Notes

Client only.

See also: GetTemperLevel, GetTemperValue, SetTemperValue, SetTemperCondition
