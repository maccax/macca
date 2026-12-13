---
name: Unnamed_14309
kind: native
category: DATAFILE
status: experimental
confidence: strong
---

# Unnamed_14309

Copies parsed entries into a destination, advances the caller’s cursor by the number copied and reports whether entries remain.

```lua
Unnamed_14309(recordId: integer, fieldCode: integer, destination: output pointer, cursor: in/out pointer): boolean
```

## Parameters

- `recordId` (integer): Identifier used to find the record.
- `fieldCode` (integer): Signed 32-bit integer in position 2. Its exact role is unresolved.
- `destination` (output pointer): Writable output storage in position 3. Its exact role is unresolved. The observed memory access extends at least 16 bytes from the base.
- `cursor` (in/out pointer): Mutable storage in position 4. Its exact role is unresolved. The observed memory access extends at least 4 bytes from the base.

## Returns

Boolean.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_14309` is a placeholder. An idea? Open an issue.
