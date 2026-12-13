---
name: Unnamed_15166
kind: native
category: PERSCHAR
status: experimental
confidence: guess
---

# Unnamed_15166

Populates a managed output collection while counting selected entries. The low flag bit changes the filter. The low-word token 65535 is rejected.

```lua
Unnamed_15166(requestId: integer, valuesOut: managed array, filterFlags: uint32): boolean
```

## Parameters

- `requestId` (integer): Token obtained from the corresponding request pool.
- `valuesOut` (managed array): Live destination collection that receives the selected values.
- `filterFlags` (uint32): Filter flags. Bit zero selects the alternate filter. Observed literals include 0, 1.

## Returns

Boolean result of the operation.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_15166` is a placeholder. An idea? Open an issue.
