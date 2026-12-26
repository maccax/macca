---
name: GetScriptRecordCounterDefinitions
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# GetScriptRecordCounterDefinitions

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
