---
name: Unnamed_14080
kind: native
category: COLLECTABLE
status: experimental
confidence: strong
---

# Unnamed_14080

Writes a floating-point collectable property only when the two-code lookup succeeds.

```lua
Unnamed_14080(itemCode: integer, propertyCode: integer, result: output pointer): boolean
```

## Parameters

- `itemCode` (integer): Signed 32-bit integer in position 1. Its exact role is unresolved.
- `propertyCode` (integer): Signed 32-bit integer in position 2. Its exact role is unresolved.
- `result` (output pointer): Storage receiving the result of this operation. The observed memory access extends at least 4 bytes from the base.

## Returns

Boolean.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14080` is a placeholder. An idea? Open an issue.
