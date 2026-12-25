---
name: GetScriptRecordCounterDefinitions
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# GetScriptRecordCounterDefinitions

Returns a view of counter definitions with their count and a stride of 36 bytes.

```lua
GetScriptRecordCounterDefinitions(recordId: uint32): bytes[16]
```

## Parameters

- `recordId` (uint32): Identifier of an existing script record.

## Returns

Returns a view of counter definitions with their count and a stride of 36 bytes.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: identifier of an existing script record
print(GetScriptRecordCounterDefinitions(recordId))
```
