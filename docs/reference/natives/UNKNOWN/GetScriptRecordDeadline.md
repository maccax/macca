---
name: GetScriptRecordDeadline
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# GetScriptRecordDeadline

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the record deadline in seconds since the base year. Returns zero for a missing record.

```lua
GetScriptRecordDeadline(recordId: uint32): integer
```

## Parameters

- `recordId` (uint32): Identifier of an existing script record.

## Returns

Reads the record deadline in seconds since the base year. Returns zero for a missing record.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: identifier of an existing script record
print(GetScriptRecordDeadline(recordId))
```
