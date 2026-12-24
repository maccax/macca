---
name: IsPedUsingObjectInItemInteraction
kind: native
category: TASK
status: experimental
confidence: strong
---

# IsPedUsingObjectInItemInteraction

Checks whether the character's item interaction uses the specified object.

```lua
IsPedUsingObjectInItemInteraction(ped: Ped, object: Entity): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `object` (Entity): World object to check.

## Returns

Checks whether the character's item interaction uses the specified object.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- is the player using this object?
local function inUse(object)
    return IsPedUsingObjectInItemInteraction(PlayerPedId(), object)
end
```
