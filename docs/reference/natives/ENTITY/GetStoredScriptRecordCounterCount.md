---
name: GetStoredScriptRecordCounterCount
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetStoredScriptRecordCounterCount

Returns the number of counters stored for this record, or zero if the record is missing.

```lua
GetStoredScriptRecordCounterCount(recordId: uint32): uint32
```

## Parameters

- `recordId` (uint32): Record ID.

## Returns

Returns the number of counters stored for this record, or zero if the record is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetStoredScriptRecordCounterCount(recordId)
```
