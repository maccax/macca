---
name: HasEntityBeenDamagedByAnyObject
kind: native
category: ENTITY
status: stable
confidence: strong
---

# HasEntityBeenDamagedByAnyObject

Tests whether the entity's damage history includes an object.

```lua
HasEntityBeenDamagedByAnyObject(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity's damage history includes an object.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasEntityBeenDamagedByAnyObject(PlayerPedId()))
```
