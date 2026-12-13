---
name: GetEntityFromItem
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetEntityFromItem

Resolves an indexed script item to its world entity. An unresolved item gives a null reference.

```lua
GetEntityFromItem(item: integer): Entity
```

## Parameters

- `item` (integer): Script item index. Use an item obtained from an indexed item query.

## Returns

A world entity handle for the indexed item, or a null reference when unresolved.

## Notes

Client only.
