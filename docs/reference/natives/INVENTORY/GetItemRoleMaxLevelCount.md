---
name: GetItemRoleMaxLevelCount
kind: native
category: INVENTORY
status: experimental
confidence: probable
---

# GetItemRoleMaxLevelCount

Counts inventory quantities using the item’s role-level rules.

```lua
GetItemRoleMaxLevelCount(inventoryId: integer, itemHash: Hash, roleKey: Hash = 0): int64
```

## Parameters

- `inventoryId` (integer): Inventory identifier, obtainable from InventoryGetInventoryIdFromPed. An unavailable inventory can be reported as -1.
- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `roleKey` (Hash): Optional lookup key selecting a role-level entry. Zero lets the game resolve the rule from the item. Observed literals include 0x00000000.

## Returns

Accumulated quantity under the selected rule, or zero for an unavailable inventory. A value of -1 can propagate through the count. Its gameplay meaning is unresolved.

## Notes

Experimental signature.
