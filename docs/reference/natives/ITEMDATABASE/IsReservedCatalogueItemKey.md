---
name: IsReservedCatalogueItemKey
kind: native
category: ITEMDATABASE
status: experimental
confidence: strong
---

# IsReservedCatalogueItemKey

Checks whether the key belongs to a small set handled separately by the catalogue.

```lua
IsReservedCatalogueItemKey(itemKey: Hash): boolean
```

## Parameters

- `itemKey` (Hash): Item database key.

## Returns

Checks whether the key belongs to a small set handled separately by the catalogue.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- itemKey: item database key
print(IsReservedCatalogueItemKey(itemKey))
```
