---
name: GetScriptRecordCounterCount
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# GetScriptRecordCounterCount

Returns the number of counters defined for the record, or zero if its definition is missing.

```lua
GetScriptRecordCounterCount(recordId: uint32): uint32
```

## Parameters

- `recordId` (uint32): Script record ID.

## Returns

The record's counter count, or 0 if the definition is missing.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptRecordCounterCount(0))
```
