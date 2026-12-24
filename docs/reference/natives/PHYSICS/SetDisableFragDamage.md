---
name: SetDisableFragDamage
kind: native
category: PHYSICS
status: stable
confidence: strong
---

# SetDisableFragDamage

Disables or restores damage to an object's destructible fragments.

```lua
SetDisableFragDamage(object: Object, disabled: boolean): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `disabled` (boolean): True suppresses the behaviour. False lifts the restriction. Observed values (1).

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- a statue that shots do not damage
local function solid(statue)
    SetDisableFragDamage(statue, true)
end
```

See also: SetDisableBreaking
