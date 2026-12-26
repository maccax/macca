---
name: GetInventoryMappingIdFromKey
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# GetInventoryMappingIdFromKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
