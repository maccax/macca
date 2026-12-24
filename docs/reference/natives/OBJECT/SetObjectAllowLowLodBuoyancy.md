---
name: SetObjectAllowLowLodBuoyancy
kind: native
category: OBJECT
status: stable
confidence: strong
---

# SetObjectAllowLowLodBuoyancy

Controls whether the object may use low-detail buoyancy.

```lua
SetObjectAllowLowLodBuoyancy(object: Object, enabled: boolean): void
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
-- a crate that still floats when the player is far
local function float(crate)
    SetObjectAllowLowLodBuoyancy(crate, true)
end
```
