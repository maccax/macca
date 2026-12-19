---
name: Unnamed_14786
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# Unnamed_14786

Looks up an object in the current context using three codes and a 16-byte key. On success, writes a 40-byte record and returns true. The fields have unknown meanings.

```lua
Unnamed_14786(firstCode: integer, secondCode: integer, thirdCode: integer, keyData: bytes[16]): (boolean, bytes[40])
```

## Parameters

- `firstCode` (integer): First lookup code.
- `secondCode` (integer): Second code, one in readable calls.
- `thirdCode` (integer): Third lookup code.
- `keyData` (bytes[16]): By-value data participating in the lookup key.

## Returns

- `result` (boolean): result
- `output` (bytes[40]): output

## Notes

Experimental client call.

See also: GetIdOfThisThread

Nobody knows its real name yet: `Unnamed_14786` is a placeholder. An idea? Open an issue.
