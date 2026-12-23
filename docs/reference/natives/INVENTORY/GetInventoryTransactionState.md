---
name: GetInventoryTransactionState
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# GetInventoryTransactionState

Tells what became of a change asked to an inventory.

```lua
GetInventoryTransactionState(inventoryId: integer, transactionId: integer): integer
```

## Parameters

- `inventoryId` (integer): The inventory, from InventoryGetInventoryIdFromPed.
- `transactionId` (integer): The number a function like RemoveWeaponFromPedByGuid gave.

## Returns

1 waiting, 5 done, 6 refused, 0 unknown or forgotten.

## Notes

Client only. Seen in game on 23/12/2026. The answer is there on the next frame, and the game forgets it two frames later.

## Example

```lua
local me = PlayerPedId()
local inventory = InventoryGetInventoryIdFromPed(me)
local found, guid = GetPedWeaponGuidAtAttachPoint(me, 0, false)
if found then
    local change = RemoveWeaponFromPedByGuid(me, guid)
    Wait(0)
    print(GetInventoryTransactionState(inventory, change) == 6 and 'refused' or 'done')
end
```

See also: GetInventoryTransactionInfo, RemoveWeaponFromPedByGuid
