---
name: SetScriptRecordIntBySelector
kind: native
category: UNKNOWN
status: experimental
confidence: verified
---

# SetScriptRecordIntBySelector

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets a record integer with selector 6, 8, 9 or 10.

```lua
SetScriptRecordIntBySelector(recordId: uint32, selector: uint32, value: integer): void
```

## Parameters

- `recordId` (uint32): Identifier of an existing script record.
- `selector` (uint32): The integer to write: 6, 8, 9 or 10, as in GetScriptRecordIntBySelector.
- `value` (integer): Integer to store.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: identifier of an existing script record
-- selector: selector used to read this integer
-- value: integer to store
SetScriptRecordIntBySelector(recordId, selector, value)
```
