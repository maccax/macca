---
name: SetScriptRecordState
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# SetScriptRecordState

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetScriptRecordState(0, 0)
```
