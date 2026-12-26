---
name: SetObjectBurnLevel
kind: native
category: OBJECT
status: stable
confidence: strong
---

# SetObjectBurnLevel

Changes the burn state of the object's drawable.

```lua
SetObjectBurnLevel(object: Object, burnLevel: number, burnOption: boolean = false): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `burnLevel` (number): Level to apply. Its scale and accepted range are not confirmed yet.
- `burnOption` (boolean): Chooses between applying the level and an alternate burn-state path.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the look of a burnt object
local function burnt(object)
    SetObjectBurnLevel(object, 1.0, true)
end
```
