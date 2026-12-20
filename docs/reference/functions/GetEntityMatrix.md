---
name: GetEntityMatrix
kind: function
category: ENTITY
status: stable
confidence: verified
---

# GetEntityMatrix

Gives the three directions and the position of an entity.

```lua
GetEntityMatrix(entity: Entity): vector3, vector3, vector3, vector3
```

## Parameters

- `entity` (Entity): The entity.

## Returns

Forward, right, up, position.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local forward, right, up, at = GetEntityMatrix(PlayerPedId())
```

See also: GetEntityForwardVector, GetEntityCoords
