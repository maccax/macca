---
name: DoesInventoryEntryMatchType
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# DoesInventoryEntryMatchType

Checks whether the inventory entry has the requested type. A missing entry returns false.

```lua
DoesInventoryEntryMatchType(inventoryId: uint32, entryKey: integer, typeKey: Hash): boolean
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to inspect.
- `entryKey` (integer): Entry key within this inventory.
- `typeKey` (Hash): Expected type key, 0xA9CC1A47 for a parent with child entries.

## Returns

True if the inventory entry exists and has the requested type.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesInventoryEntryMatchType(0, 0, typeKey))
```
