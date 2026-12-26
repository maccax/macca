---
name: SetCarriablePickupLight
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetCarriablePickupLight

Changes the pickup light on a carriable entity.

```lua
SetCarriablePickupLight(carriable: Entity, enabled: boolean): void
```

## Parameters

- `carriable` (Entity): Handle of an entity that supports carrying.
- `enabled` (boolean): True enables the behaviour described here. False clears it. Seen in the game: 0, 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the light that shows that an object can be carried
local function showIt(object)
    SetCarriablePickupLight(object, true)
end
```
