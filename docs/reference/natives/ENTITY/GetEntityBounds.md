---
name: GetEntityBounds
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityBounds

Writes opposite corners of the entity bounding box.

```lua
GetEntityBounds(entity: Entity): (vector3, vector3)
```

## Parameters

- `entity` (Entity): Entity to use.

## Returns

- `firstCorner` (vector3): Receives one corner of the bounding box.
- `secondCorner` (vector3): Receives one corner of the bounding box.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local firstCorner, secondCorner = GetEntityBounds(PlayerPedId())
print(firstCorner, secondCorner)
```
