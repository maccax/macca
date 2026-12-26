---
name: IsReservedCatalogueItemKey
kind: native
category: ITEMDATABASE
status: stable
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

True if the key belongs to the set handled separately by the catalogue.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsReservedCatalogueItemKey(itemKey))
```
