---
name: DoesScriptRecordValueMatch
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# DoesScriptRecordValueMatch

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether a stored record value matches the supplied integer. A missing record returns false.

```lua
DoesScriptRecordValueMatch(recordId: integer, expectedValue: integer): boolean
```

## Parameters

- `recordId` (integer): Record ID.
- `expectedValue` (integer): Integer to compare.

## Returns

Checks whether a stored record value matches the supplied integer. A missing record returns false.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: record ID
-- expectedValue: integer to compare
print(DoesScriptRecordValueMatch(recordId, expectedValue))
```
