---
name: SetScriptRecordFlagByIndex
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# SetScriptRecordFlagByIndex

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Changes an indexed record flag only when its current state differs.

```lua
SetScriptRecordFlagByIndex(recordId: uint32, bitIndex: uint32, enabled: boolean, option: integer): void
```

## Parameters

- `recordId` (uint32): Identifier of an existing script record.
- `bitIndex` (uint32): Index in the flags word.
- `enabled` (boolean): New flag value.
- `option` (integer): Additional processing option, zero observed.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: identifier of an existing script record
-- bitIndex: index in the flags word
-- option: additional processing option, zero observed
SetScriptRecordFlagByIndex(recordId, bitIndex, true, option)
```
