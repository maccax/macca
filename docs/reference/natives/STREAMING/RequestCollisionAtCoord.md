---
name: RequestCollisionAtCoord
kind: native
category: STREAMING
status: stable
confidence: strong
---

# RequestCollisionAtCoord

Asks for the ground (its collisions) at a place of the world.

```lua
RequestCollisionAtCoord(position: vector3): void
```

## Parameters

- `position` (vector3): The place in the world.

## Returns

No return value.

## Notes

Client only. Call it each frame until HasCollisionLoadedAroundPosition returns true, for example before placing characters far from the player. There is one place only, shared with RequestAdditionalCollisionAtCoord: the last call of a frame replaces the others, and it counts for that frame. For several places, ask for one per frame, in turn. It loads the piece of ground under the point, not the pieces next to it. When the ground is missing within 8 metres of the player, the game stops its clock until it is there: a car that outruns the loading freezes, with everyone around it.

## Example

```lua
local x, y, z = -6723.4, 2208.4, 18.0
local deadline = GetGameTimer() + 10000
while not HasCollisionLoadedAroundPosition(vector3(x, y, z)) and GetGameTimer() < deadline do
    RequestCollisionAtCoord(vector3(x, y, z))
    Wait(0)
end
```

See also: HasCollisionLoadedAroundPosition, RequestAdditionalCollisionAtCoord, SetEntityLoadCollisionFlag
