---
name: GetCharacterInventoryItemGuid
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# GetCharacterInventoryItemGuid

Gives the place of a character in an inventory: what they own is under it.

```lua
GetCharacterInventoryItemGuid(inventoryId: integer): bytes[16]
```

## Parameters

- `inventoryId` (integer): ID of the inventory to use.

## Returns

- `guidOut` (bytes[16]): Instance ID as four 32-bit words.

## Notes

Client only. Seen in game on 23/12/2026. The inventory of the player holds both characters of the story, and this one is the character being played.

## Example

```lua
local inventory = InventoryGetInventoryIdFromPed(PlayerPedId())
local found, record = InventoryGetInventoryItem(inventory, GetCharacterInventoryItemGuid(inventory))
if found then print(string.unpack('<I4', record, 57) .. ' things right under the character') end
```

See also: GetInventoryRootItemGuid, InventoryGetInventoryItem, InventoryGetInventoryItemChild
