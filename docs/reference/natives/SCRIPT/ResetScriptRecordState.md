---
name: ResetScriptRecordState
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# ResetScriptRecordState

Updates a record and may reset its state depending on the option.

```lua
ResetScriptRecordState(recordId: integer, option: boolean = false): void
```

## Parameters

- `recordId` (integer): Identifier used to find the record.
- `option` (boolean): Selects how the record is reset.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetScriptRecordState(0, true)
```
