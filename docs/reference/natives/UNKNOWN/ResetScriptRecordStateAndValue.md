---
name: ResetScriptRecordStateAndValue
kind: native
category: UNKNOWN
status: experimental
confidence: verified
---

# ResetScriptRecordStateAndValue

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Resets the state and value of a marked record. Repeated calls have no effect until it is marked again.

```lua
ResetScriptRecordStateAndValue(recordId: integer): void
```

## Parameters

- `recordId` (integer): Record ID.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: record ID
ResetScriptRecordStateAndValue(recordId)
```
