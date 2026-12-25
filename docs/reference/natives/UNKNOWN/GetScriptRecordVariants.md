---
name: GetScriptRecordVariants
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# GetScriptRecordVariants

Returns a view of selectable record variants with their count and a stride of 16 bytes.

```lua
GetScriptRecordVariants(recordId: uint32): bytes[16]
```

## Parameters

- `recordId` (uint32): Identifier of an existing script record.

## Returns

Returns a view of selectable record variants with their count and a stride of 16 bytes.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: identifier of an existing script record
print(GetScriptRecordVariants(recordId))
```
