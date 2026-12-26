---
name: IsMissionInventoryMapped
kind: native
category: INVENTORY
status: stable
confidence: strong
---

# IsMissionInventoryMapped

Checks whether the current mission inventory has a recognised mapping.

```lua
IsMissionInventoryMapped(): boolean
```

## Returns

True if the current mission inventory has a recognized mapping.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsMissionInventoryMapped())
```
