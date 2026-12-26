---
name: SetScriptRecordState
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# SetScriptRecordState

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Changes the existing record state using the low eight bits.

```lua
SetScriptRecordState(recordId: integer, value: uint32): void
```

## Parameters

- `recordId` (integer): Record ID.
- `value` (uint32): New single-byte state.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: record ID
-- value: new single-byte state
SetScriptRecordState(recordId, value)
```
