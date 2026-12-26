---
name: GetEntityUprightValue
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityUprightValue

Returns the world Z component of the entity's up axis, approximately -1 inverted and +1 upright.

```lua
GetEntityUprightValue(entity: Entity): number
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

The world Z component of the entity's up axis, approximately -1 inverted and +1 upright.

## Notes

Client only. A level entity normally gives +1. An entity that does not exist gives 0. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityUprightValue(PlayerPedId()))
```
