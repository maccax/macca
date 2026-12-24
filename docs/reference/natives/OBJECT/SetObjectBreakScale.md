---
name: SetObjectBreakScale
kind: native
category: OBJECT
status: stable
confidence: strong
---

# SetObjectBreakScale

Sets the object's breakage scale factor.

```lua
SetObjectBreakScale(object: Object, breakScale: number): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `breakScale` (number): Multiplier on the object's breakage response. A model-dependent range is possible.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- as easy to break as the game made it
local function usual(object)
    SetObjectBreakScale(object, 1.0)
end
```
