---
name: GetInventoryMappingIdFromKey
kind: native
category: INVENTORY
status: stable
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

The inventory mapping ID for the key, or -1 if the key is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetInventoryMappingIdFromKey(inventoryKey))
```
