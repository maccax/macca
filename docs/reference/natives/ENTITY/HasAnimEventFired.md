---
name: HasAnimEventFired
kind: native
category: ENTITY
status: stable
confidence: strong
---

# HasAnimEventFired

Tests an animation event tag on the entity.

```lua
HasAnimEventFired(entity: Entity, animEvent: Hash): boolean
```

## Parameters

- `entity` (Entity): Entity playing the animation.
- `animEvent` (Hash): Animation event tag.

## Returns

True if the animation event has fired.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasAnimEventFired(PlayerPedId(), animEvent))
```
