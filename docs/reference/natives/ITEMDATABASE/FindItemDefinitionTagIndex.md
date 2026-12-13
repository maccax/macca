---
name: FindItemDefinitionTagIndex
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# FindItemDefinitionTagIndex

Finds the first matching item tag in the caller's list and writes its list index. The initial output is minus one.

```lua
FindItemDefinitionTagIndex(itemCode: uint32, tagList: managed list, indexOut: output buffer (4 bytes minimum), unused: integer): boolean
```

## Parameters

- `itemCode` (uint32): Code selecting an item definition.
- `tagList` (managed list): List descriptor with a data pointer and an element count.
- `indexOut` (output buffer (4 bytes minimum)): Writable caller-owned index storage.
- `unused` (integer): Word passed by the adapter and ignored on the identified path. Observed literals include 0.

## Returns

Boolean result of the operation.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.
