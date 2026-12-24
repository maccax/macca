---
name: SetObjectTakesDamageFromCollidingWithBuildings
kind: native
category: OBJECT
status: stable
confidence: strong
---

# SetObjectTakesDamageFromCollidingWithBuildings

Controls whether building collisions damage the object.

```lua
SetObjectTakesDamageFromCollidingWithBuildings(object: Object, enabled: boolean): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `enabled` (boolean): True enables the behaviour described here. False clears it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- it breaks when it hits a wall
local function fragile(object)
    SetObjectTakesDamageFromCollidingWithBuildings(object, true)
end
```
