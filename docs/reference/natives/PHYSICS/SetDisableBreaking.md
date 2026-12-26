---
name: SetDisableBreaking
kind: native
category: PHYSICS
status: stable
confidence: strong
---

# SetDisableBreaking

Disables or restores breaking on a destructible object.

```lua
SetDisableBreaking(object: Object, disabled: boolean): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `disabled` (boolean): True suppresses the behaviour. False lifts the restriction. Seen in the game: 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- a window that does not break
local function unbreakable(window)
    SetDisableBreaking(window, true)
end
```

See also: SetDisableFragDamage
