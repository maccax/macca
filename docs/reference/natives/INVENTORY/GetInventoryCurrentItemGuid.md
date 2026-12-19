---
name: GetInventoryCurrentItemGuid
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# GetInventoryCurrentItemGuid

Copies the selected inventory's current item identifier into an output buffer.

```lua
GetInventoryCurrentItemGuid(inventoryId: integer): bytes[16]
```

## Parameters

- `inventoryId` (integer): Identifier of the inventory supplying the selected entry.

## Returns

- `output` (bytes[16]): output

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local output = GetInventoryCurrentItemGuid(0)
print(output)
```
