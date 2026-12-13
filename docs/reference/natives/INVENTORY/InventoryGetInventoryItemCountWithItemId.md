---
name: InventoryGetInventoryItemCountWithItemId
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# InventoryGetInventoryItemCountWithItemId

Returns the total quantity of the requested item across matching inventory stacks.

```lua
InventoryGetInventoryItemCountWithItemId(inventoryId: integer, itemHash: Hash, filter: boolean): int64
```

## Parameters

- `inventoryId` (integer): Inventory ID from InventoryGetInventoryIdFromPed. -1 denotes an unavailable inventory.
- `itemHash` (Hash): Item definition name or hash. "currency_cash" selects cash.
- `filter` (boolean): true applies an extra item filter. Its selection criteria remain unknown.

## Returns

The total quantity of the requested item across matching inventory stacks.

## Notes

Client only. This is a quantity across matching stacks. It does not identify a specific wallet or bank account.

## Example

```lua
local inv = InventoryGetInventoryIdFromPed(PlayerPedId())
if DoesInventoryExist(inv) then print(InventoryGetInventoryItemCountWithItemId(inv, "currency_cash", false)) end
```

See also: InventoryGetInventoryIdFromPed, DoesInventoryExist, GetPedMoney, SetPedMoney
