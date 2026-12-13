---
name: GetTemperLevel
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetTemperLevel

Converts the protagonist’s temper score to a level. Known levels include 2, 4, 5 and 7. A missing character record yields 6.

```lua
GetTemperLevel(characterHash: Hash): integer
```

## Parameters

- `characterHash` (Hash): Protagonist name or hash. Use "jason" (0x257E5BAC) or "lucia" (0x2FE5AF54).

## Returns

Temper level. Known levels are 2 (psycho), 4 (violent), 5 (hardened) and 7 (professional). A missing character yields 6.

## Notes

Client only.

See also: GetTemperCondition, GetTemperValue, SetTemperValue, SetTemperCondition
