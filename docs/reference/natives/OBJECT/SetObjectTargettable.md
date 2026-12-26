---
name: SetObjectTargettable
kind: native
category: OBJECT
status: stable
confidence: strong
---

# SetObjectTargettable

Controls whether the object can be targeted.

```lua
SetObjectTargettable(object: Object, targetable: boolean): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `targetable` (boolean): True allows targeting. False clears that targetable state. Seen in the game: 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- a target of a shooting range: the aim can lock on it
local function asTarget(object)
    SetObjectTargettable(object, true)
end
```
