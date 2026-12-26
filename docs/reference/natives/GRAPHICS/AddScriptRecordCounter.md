---
name: AddScriptRecordCounter
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# AddScriptRecordCounter

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds a defined counter to the record if it is not already present.

```lua
AddScriptRecordCounter(recordId: uint32, counterKey: Hash): void
```

## Parameters

- `recordId` (uint32): Identifier of an existing script record.
- `counterKey` (Hash): Hash of a counter declared in the record definition.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: identifier of an existing script record
-- counterKey: hash of a counter declared in the record definition
AddScriptRecordCounter(recordId, counterKey)
```
