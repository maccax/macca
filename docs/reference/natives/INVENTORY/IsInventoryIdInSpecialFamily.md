---
name: IsInventoryIdInSpecialFamily
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# IsInventoryIdInSpecialFamily

Recognizes special inventory IDs with prefix 0xC0 or 0xD0 regardless of registration.

```lua
IsInventoryIdInSpecialFamily(inventoryId: uint32): boolean
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to inspect.

## Returns

True if the inventory ID starts with 0xC0 or 0xD0, regardless of registration.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsInventoryIdInSpecialFamily(0))
```
