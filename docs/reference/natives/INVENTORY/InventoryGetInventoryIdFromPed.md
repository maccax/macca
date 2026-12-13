---
name: InventoryGetInventoryIdFromPed
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# InventoryGetInventoryIdFromPed

Returns the ped’s inventory ID, or −1 if unavailable.

```lua
InventoryGetInventoryIdFromPed(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The ped’s inventory ID, or −1 if unavailable.

## Notes

Client only.

## Example

```lua
local inventory = InventoryGetInventoryIdFromPed(PlayerPedId())
if inventory ~= -1 then print(DoesInventoryExist(inventory)) end
```

See also: DoesInventoryExist, InventoryGetInventoryItemCountWithItemId
