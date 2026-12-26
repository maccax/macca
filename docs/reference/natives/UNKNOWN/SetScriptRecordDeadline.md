---
name: SetScriptRecordDeadline
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# SetScriptRecordDeadline

Sets the record deadline in seconds since the base year.

```lua
SetScriptRecordDeadline(recordId: uint32, deadline: integer): void
```

## Parameters

- `recordId` (uint32): Identifier of an existing script record.
- `deadline` (integer): Deadline in seconds since the game's base year.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetScriptRecordDeadline(0, 0)
```
