---
name: EnsureObjectInventory
kind: native
category: INVENTORY
status: stable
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

True if the object has an inventory component after the request.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- crate: an object of your script
print(EnsureObjectInventory(crate))
```
