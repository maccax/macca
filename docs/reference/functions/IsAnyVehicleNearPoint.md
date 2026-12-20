---
name: IsAnyVehicleNearPoint
kind: function
category: VEHICLE
status: stable
confidence: verified
---

# IsAnyVehicleNearPoint

Tells whether a vehicle is near a place.

```lua
IsAnyVehicleNearPoint(x: number, y: number, z: number, radius: number): boolean
```

## Parameters

- `x` (number): X world coordinate.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate.
- `radius` (number): Radius in metres.

## Returns

true when there is one.

## Notes

Client only. A vector3 can replace x, y and z. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
if not IsAnyVehicleNearPoint(120.0, -40.0, 8.0, 3.0) then print("free") end
```

See also: GetGamePool
