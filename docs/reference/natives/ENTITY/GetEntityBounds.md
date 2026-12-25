---
name: GetEntityBounds
kind: native
category: ENTITY
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetEntityBounds(PlayerPedId()))
```
