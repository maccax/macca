---
name: Unnamed_15176
kind: native
category: COLLECTABLE
status: experimental
confidence: probable
---

# Unnamed_15176

Looks up a collectable property by three codes, writes its value and reports lookup success separately.

```lua
Unnamed_15176(groupCode: integer, itemCode: integer, propertyCode: integer, result: output pointer): boolean
```

## Parameters

- `groupCode` (integer): Signed 32-bit integer in position 1. Its exact role is unresolved.
- `itemCode` (integer): Signed 32-bit integer in position 2. Its exact role is unresolved.
- `propertyCode` (integer): Signed 32-bit integer in position 3. Its exact role is unresolved.
- `result` (output pointer): Storage receiving the result of this operation. The observed memory access extends at least 4 bytes from the base.

## Returns

Boolean.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_15176` is a placeholder. An idea? Open an issue.
