---
name: GetObjectFragmentDamageHealth
kind: native
category: OBJECT
status: stable
confidence: strong
---

# GetObjectFragmentDamageHealth

Returns the fragment damage-health reading for the object.

```lua
GetObjectFragmentDamageHealth(object: Object, healthOptionA: boolean = false, healthOptionB: boolean = false): number
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `healthOptionA` (boolean): True divides a current whole-object measurement by its reference value. False calculates a fraction across fragment entries.
- `healthOptionB` (boolean): Selects which entries contribute to the per-fragment fraction when healthOptionA is false. The exact category is not confirmed yet.

## Returns

The fragment damage-health reading for the object.

## Notes

Client only. An object that does not exist yields 1.0. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- how much of it is left
local function state(object)
    return GetObjectFragmentDamageHealth(object, true, true)
end
```
