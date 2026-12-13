---
name: Unnamed_13753
kind: native
category: DATAFILE
status: experimental
confidence: strong
---

# Unnamed_13753

Finds a field in parsed data for the selected record and writes its index on success.

```lua
Unnamed_13753(recordId: integer, fieldCode: integer, fieldIndex: output pointer, selector: integer): boolean
```

## Parameters

- `recordId` (integer): Identifier used to find the record.
- `fieldCode` (integer): Signed 32-bit integer in position 2. Its exact role is unresolved.
- `fieldIndex` (output pointer): Index of the selected field. The observed memory access extends at least 4 bytes from the base.
- `selector` (integer): Selects the record to inspect.

## Returns

Boolean.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_13753` is a placeholder. An idea? Open an issue.
