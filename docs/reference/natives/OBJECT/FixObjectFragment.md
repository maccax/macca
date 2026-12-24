---
name: FixObjectFragment
kind: native
category: OBJECT
status: stable
confidence: strong
---

# FixObjectFragment

Requests repair of the object's fragment.

```lua
FixObjectFragment(object: Object): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- as new
local function repair(object)
    if HasObjectBeenBroken(object, true) then FixObjectFragment(object) end
end
```
