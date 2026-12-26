---
name: GetScriptRecordDeadline
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# GetScriptRecordDeadline

Reads the record deadline in seconds since the base year. Returns zero for a missing record.

```lua
GetScriptRecordDeadline(recordId: uint32): integer
```

## Parameters

- `recordId` (uint32): Identifier of an existing script record.

## Returns

The record deadline in seconds since the base year, or 0 if the record is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptRecordDeadline(0))
```
