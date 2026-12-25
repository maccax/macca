---
name: GetInventoryMappingIdFromKey
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# GetInventoryMappingIdFromKey

Returns the associated ID in the inventory mapping table, or -1 for a missing key.

```lua
GetInventoryMappingIdFromKey(inventoryKey: Hash): integer
```

## Parameters

- `inventoryKey` (Hash): Registered inventory key.

## Returns

Returns the associated ID in the inventory mapping table, or -1 for a missing key.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- inventoryKey: registered inventory key
print(GetInventoryMappingIdFromKey(inventoryKey))
```
