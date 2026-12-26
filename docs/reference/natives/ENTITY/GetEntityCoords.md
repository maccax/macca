---
name: GetEntityCoords
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityCoords

Reads an entity's world position, optionally resolving an associated object.

```lua
GetEntityCoords(entity: Entity, useEntity: boolean = true): vector3
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.
- `useEntity` (boolean): true reads the requested entity, false can select an associated object. Default is true.

## Returns

World coordinates in x, y, z order. A reference that does not exist gives a zero vector.

## Notes

Client and server. On the server: its last accepted position, from the game of the player who simulates it; a zero vector for an entity the server does not know. It takes the entity only.

## Example

```lua
local p = GetEntityCoords(PlayerPedId())
print(p.x, p.y, p.z)
```

See also: SetEntityCoordsNoOffset, SetEntityRotation
