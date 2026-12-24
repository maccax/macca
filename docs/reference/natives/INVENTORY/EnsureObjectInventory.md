---
name: EnsureObjectInventory
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# EnsureObjectInventory

Tries to add an inventory component to the object if needed. Reports whether the component exists after the request.

```lua
EnsureObjectInventory(object: Entity): boolean
```

## Parameters

- `object` (Entity): World object to check.

## Returns

Tries to add an inventory component to the object if needed. Reports whether the component exists after the request.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- a box that can hold things
local function asContainer(box)
    return EnsureObjectInventory(box)
end
```
