---
name: GetEntityInventoryId
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# GetEntityInventoryId

Reads an identifier from an inventory-related owner component. A missing owner or component yields -1.

```lua
GetEntityInventoryId(owner: Entity): integer
```

## Parameters

- `owner` (Entity): Owner entity with the required inventory component.

## Returns

Signed 32-bit result.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityInventoryId(PlayerPedId()))
```
