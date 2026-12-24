---
name: SetObjectInteractionPreset
kind: native
category: OBJECT
status: stable
confidence: verified
---

# SetObjectInteractionPreset

Selects an interaction preset for the object.

```lua
SetObjectInteractionPreset(object: Object, presetId: integer = 0): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `presetId` (integer): Interaction preset selector for this object. The preset list depends on the object. Observed values (0).

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- back to the first way of using it
local function usual(object)
    SetObjectInteractionPreset(object, 0)
end
```
