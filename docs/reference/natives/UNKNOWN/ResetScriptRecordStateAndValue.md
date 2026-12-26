---
name: ResetScriptRecordStateAndValue
kind: native
category: UNKNOWN
status: stable
confidence: verified
---

# ResetScriptRecordStateAndValue

Resets the state and value of a marked record. Repeated calls have no effect until it is marked again.

```lua
ResetScriptRecordStateAndValue(recordId: integer): void
```

## Parameters

- `recordId` (integer): Record ID.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetScriptRecordStateAndValue(0)
```
