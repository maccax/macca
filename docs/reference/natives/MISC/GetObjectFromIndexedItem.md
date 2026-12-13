---
name: GetObjectFromIndexedItem
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetObjectFromIndexedItem

Resolves the indexed item to a world object.

```lua
GetObjectFromIndexedItem(item: integer): Entity
```

## Parameters

- `item` (integer): Script item index. Use an item obtained from an indexed item query.

## Returns

A world entity handle for the indexed item, or a null reference when unresolved.

## Notes

Client only.
