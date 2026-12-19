---
name: IsSpecialInventoryRegistered
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# IsSpecialInventoryRegistered

Tests the supplied inventory identifier against the inventory manager.

```lua
IsSpecialInventoryRegistered(inventoryId: integer): boolean
```

## Parameters

- `inventoryId` (integer): Identifier of the inventory supplying the selected entry.

## Returns

The outcome of the test described here.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsSpecialInventoryRegistered(0))
```
