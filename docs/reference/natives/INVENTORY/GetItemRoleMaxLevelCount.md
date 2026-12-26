---
name: GetItemRoleMaxLevelCount
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# GetItemRoleMaxLevelCount

Counts inventory quantities using the item's role-level rules.

```lua
GetItemRoleMaxLevelCount(inventoryId: integer, itemHash: Hash, roleKey: Hash = 0): int64
```

## Parameters

- `inventoryId` (integer): Inventory identifier, obtainable from InventoryGetInventoryIdFromPed. An unavailable inventory can be reported as -1.
- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `roleKey` (Hash): Optional role level key. Zero lets the engine determine the rule from the item.

## Returns

Accumulated quantity under the selected rule, or zero for an unavailable inventory. A value of -1 can propagate through the count. What it means in the game is not known yet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local inventory = InventoryGetInventoryIdFromPed(PlayerPedId())
print(GetItemRoleMaxLevelCount(inventory, itemHash))
```
