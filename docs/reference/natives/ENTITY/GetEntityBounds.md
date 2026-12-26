---
name: GetEntityBounds
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetEntityBounds

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
