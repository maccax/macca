---
name: GetTemperValue
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# GetTemperValue

Reads the protagonist’s raw temper score, including negative values. Returns zero if the record is missing.

```lua
GetTemperValue(characterHash: Hash): number
```

## Parameters

- `characterHash` (Hash): Protagonist name or hash. Use "jason" (0x257E5BAC) or "lucia" (0x2FE5AF54).

## Returns

Raw temper score, or zero if unavailable.

## Notes

Client only.

See also: GetTemperLevel, GetTemperCondition, SetTemperValue, SetTemperCondition
