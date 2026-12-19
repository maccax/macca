---
name: ResetScriptRecordState
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# ResetScriptRecordState

Updates a record and may reset its state depending on the option.

```lua
ResetScriptRecordState(recordId: integer, option: boolean): void
```

## Parameters

- `recordId` (integer): Identifier used to find the record.
- `option` (boolean): Selects how the record is reset.

## Returns

No return value.

## Notes

Experimental client call.
