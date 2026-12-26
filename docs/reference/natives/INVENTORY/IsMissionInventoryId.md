---
name: IsMissionInventoryId
kind: native
category: INVENTORY
status: stable
confidence: verified
---

# IsMissionInventoryId

Checks for mission IDs from 0xC0000006 through 0xC0000008. Does not check existence.

```lua
IsMissionInventoryId(inventoryId: uint32): boolean
```

## Parameters

- `inventoryId` (uint32): ID of the inventory to inspect.

## Returns

True if the ID falls between 0xC0000006 and 0xC0000008 inclusive, regardless of existence.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsMissionInventoryId(0))
```
