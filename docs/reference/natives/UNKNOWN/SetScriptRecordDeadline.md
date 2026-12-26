---
name: SetScriptRecordDeadline
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# SetScriptRecordDeadline

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: identifier of an existing script record
-- deadline: deadline in seconds since the game's base year
SetScriptRecordDeadline(recordId, deadline)
```
