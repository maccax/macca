---
name: Unnamed_15442
kind: native
category: COLLECTABLE
status: experimental
confidence: strong
---

# Unnamed_15442

Reads a floating-point property selected by three codes into caller-owned storage. Returns lookup success.

```lua
Unnamed_15442(groupCode: integer, itemCode: integer, propertyCode: integer, result: output pointer): boolean
```

## Parameters

- `groupCode` (integer): Signed 32-bit integer in position 1. Its exact role is unresolved.
- `itemCode` (integer): Signed 32-bit integer in position 2. Its exact role is unresolved.
- `propertyCode` (integer): Signed 32-bit integer in position 3. Its exact role is unresolved.
- `result` (output pointer): Storage receiving the result of this operation. The observed memory access extends at least 4 bytes from the base.

## Returns

Boolean. Reads a floating-point property selected by three codes into caller-owned storage.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_15442` is a placeholder. An idea? Open an issue.
