---
name: SetObjectTargettableFocus
kind: native
category: OBJECT
status: stable
confidence: strong
---

# SetObjectTargettableFocus

Changes the object's targeting focus settings.

```lua
SetObjectTargettableFocus(object: Object, targetable: boolean, focusOption: boolean = false): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `targetable` (boolean): True allows targeting. False clears that targetable state.
- `focusOption` (boolean): Secondary focus switch, cleared when targeting is disabled.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the aim can lock on it, and stay on it
local function asTarget(object)
    SetObjectTargettable(object, true)
    SetObjectTargettableFocus(object, true, true)
end
```
