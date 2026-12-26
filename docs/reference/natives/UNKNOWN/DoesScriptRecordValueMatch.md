---
name: DoesScriptRecordValueMatch
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# DoesScriptRecordValueMatch

Checks whether a stored record value matches the supplied integer. A missing record returns false.

```lua
DoesScriptRecordValueMatch(recordId: integer, expectedValue: integer): boolean
```

## Parameters

- `recordId` (integer): Record ID.
- `expectedValue` (integer): Integer to compare.

## Returns

True if the record exists and its stored value equals the supplied integer.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesScriptRecordValueMatch(0, 0))
```
