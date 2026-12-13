---
name: GetItemType
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetItemType

Reads the type code of an indexed item.

```lua
GetItemType(item: integer): uint32
```

## Parameters

- `item` (integer): Script item index. Use an item obtained from an indexed item query.

## Returns

Item type code from 0 through 13. Known values include 0 for unknown, 2 for a generic volume, 3 for a sphere, 4 for a box, 5 for an aggregate and 6 for a cylinder.

## Notes

Client only.
