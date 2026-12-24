---
name: SetActivateObjectPhysicsAsSoonAsItIsUnfrozen
kind: native
category: OBJECT
status: stable
confidence: strong
---

# SetActivateObjectPhysicsAsSoonAsItIsUnfrozen

Controls whether physics activates as soon as the object is unfrozen.

```lua
SetActivateObjectPhysicsAsSoonAsItIsUnfrozen(object: Object, enabled: boolean): void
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
-- it hangs in the air, and falls as soon as it is let go
local function hang(object)
    FreezeEntityPosition(object, true)
    SetActivateObjectPhysicsAsSoonAsItIsUnfrozen(object, true)
end
local function letGo(object)
    FreezeEntityPosition(object, false)
end
```
