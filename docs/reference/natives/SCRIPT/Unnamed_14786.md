---
name: Unnamed_14786
kind: native
category: SCRIPT
status: experimental
confidence: guess
---

# Unnamed_14786

Looks up a script object by three codes and a 16-byte key. On success it writes a record extending to byte 39 and returns true. The meanings of the output fields are unresolved.

```lua
Unnamed_14786(firstCode: integer, secondCode: integer, thirdCode: integer, keyData: bytes[16], output: output pointer): boolean
```

## Parameters

- `firstCode` (integer): Signed 32-bit integer in position 1. Its exact role is unresolved.
- `secondCode` (integer): Signed 32-bit integer in position 2. Its exact role is unresolved. Observed values (1).
- `thirdCode` (integer): Signed 32-bit integer in position 3. Its exact role is unresolved.
- `keyData` (bytes[16]): By-value data participating in the lookup key.
- `output` (output pointer): Writable storage for the result.

## Returns

Boolean. On success it writes a record extending to byte 39 and returns true.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

See also: GetIdOfThisThread

Nobody knows its real name yet: `Unnamed_14786` is a placeholder. An idea? Open an issue.
