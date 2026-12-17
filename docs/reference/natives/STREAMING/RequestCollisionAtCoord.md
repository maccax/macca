---
name: RequestCollisionAtCoord
kind: native
category: STREAMING
status: stable
confidence: strong
---

# RequestCollisionAtCoord

Requests collision data around the specified world position.

```lua
RequestCollisionAtCoord(position: vector3): void
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.

## Returns

No direct return value.

## Notes

Client only. Call it each frame until HasCollisionLoadedAroundPosition returns true, for example before placing characters far from the player.

## Example

```lua
local x, y, z = -6723.4, 2208.4, 18.0
local deadline = GetGameTimer() + 10000
while not HasCollisionLoadedAroundPosition(vector3(x, y, z)) and GetGameTimer() < deadline do
    RequestCollisionAtCoord(vector3(x, y, z))
    Wait(0)
end
```
