---
name: SetNewWaypoint
kind: native
category: MAP
status: stable
confidence: strong
---

# SetNewWaypoint

Puts the waypoint of the player on the map, with its route, as if they had put it themselves.

```lua
SetNewWaypoint(x: number, y: number, z: number?): void
```

## Parameters

- `x` (number): X world coordinate.
- `y` (number): Y world coordinate.
- `z` (number): Optional. Z world coordinate; left out: the ground when it is loaded, otherwise the height of the player.

## Returns

No return value.

## Notes

Client only. It replaces the point the player had put.

## Example

```lua
SetNewWaypoint(120.0, -40.0)
if IsWaypointActive() then print(GetWaypointCoords()) end
```

See also: SetWaypointOff, IsWaypointActive, GetWaypointCoords
