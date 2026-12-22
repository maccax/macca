---
name: DestroyItemSet
kind: native
category: ITEMSETS
status: stable
confidence: verified
---

# DestroyItemSet

Destroys a set of entities, once it is read.

```lua
DestroyItemSet(itemSet: integer): void
```

## Parameters

- `itemSet` (integer): Live set handle returned by CreateItemSet. Only destroy or clear a set you own.

## Returns

No return value.

## Notes

Client only. Seen in game on 22/12/2026. The entities it held stay in the world.

## Example

```lua
local set = CreateItemSet(true)
GetEntitiesNearPoint(GetEntityCoords(PlayerPedId()), 20.0, set, 1)
print(GetItemSetSize(set))
DestroyItemSet(set)
```

See also: CreateItemSet, GetIndexedItemInItemSet, IsItemSetValid
