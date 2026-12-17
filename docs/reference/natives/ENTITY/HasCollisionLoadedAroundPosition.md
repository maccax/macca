---
name: HasCollisionLoadedAroundPosition
kind: native
category: ENTITY
status: stable
confidence: strong
---

# HasCollisionLoadedAroundPosition

Tests whether world collision data is loaded around the supplied point.

```lua
HasCollisionLoadedAroundPosition(position: vector3): boolean
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.

## Returns

True if world collision data is loaded around the supplied point.

## Notes

Client only. Ask for it with RequestCollisionAtCoord, then wait a few frames: far from the player it takes a moment.

## Example

```lua
local x, y, z = -6723.4, 2208.4, 18.0
local deadline = GetGameTimer() + 10000
while not HasCollisionLoadedAroundPosition(vector3(x, y, z)) and GetGameTimer() < deadline do
    RequestCollisionAtCoord(vector3(x, y, z))
    Wait(0)
end
```
