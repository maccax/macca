---
name: IsMissionInventoryMapped
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# IsMissionInventoryMapped

Checks whether the current mission inventory has a recognised mapping.

```lua
IsMissionInventoryMapped(): boolean
```

## Returns

Checks whether the current mission inventory has a recognised mapping.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsMissionInventoryMapped())
```
