---
name: GetInventoryRootItemGuid
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# GetInventoryRootItemGuid

Writes the root item's 16-byte identifier when the inventory and root entry exist. Failure leaves the output intact.

```lua
GetInventoryRootItemGuid(inventoryId: uint32): bytes[16]
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to use.

## Returns

- `itemGuid` (bytes[16]): Instance ID as four 32-bit words.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local itemGuid = GetInventoryRootItemGuid(0)
print(itemGuid)
```
