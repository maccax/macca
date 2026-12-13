---
name: Unnamed_15301
kind: native
category: COLLECTABLE
status: experimental
confidence: strong
---

# Unnamed_15301

Looks up three codes and writes a one-byte property when the record is found. The boolean reports lookup success.

```lua
Unnamed_15301(groupCode: integer, itemCode: integer, propertyCode: integer, result: output pointer): boolean
```

## Parameters

- `groupCode` (integer): Signed 32-bit integer in position 1. Its exact role is unresolved.
- `itemCode` (integer): Signed 32-bit integer in position 2. Its exact role is unresolved.
- `propertyCode` (integer): Signed 32-bit integer in position 3. Its exact role is unresolved.
- `result` (output pointer): Storage receiving the result of this operation. The observed memory access extends at least 1 bytes from the base.

## Returns

Boolean.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_15301` is a placeholder. An idea? Open an issue.
