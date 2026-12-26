---
name: TaskGoToCoordAnyMeans
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskGoToCoordAnyMeans

Sends a ped to a place, on foot or by car: the game chooses.

```lua
TaskGoToCoordAnyMeans(ped: Ped, destination: vector3, moveBlendRatio: number, vehicle: Vehicle, drivingStyle: uint32 = 1065091, range: number = -1): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `destination` (vector3): World position to reach, in x, y, z order.
- `moveBlendRatio` (number): How fast on foot: 1.0 walks, 3.0 runs.
- `vehicle` (Vehicle): The car to take. 0: the ped picks one itself, if it finds any.
- `drivingStyle` (uint32): 32-bit combination of driving behaviour flags. Individual bits are only partly understood. Seen in the game: 1065091.
- `range` (number): Range setting for this task. Special negative values may be task-specific. Seen in the game: -1.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Seen in game on 25/12/2026, with vehicle at 0: sent 300 m away, the ped took an empty car parked 8 m from it, three to nine seconds after the order; sent 58 m away, it went on foot, along the roads rather than straight. To make it go straight, on foot: TaskGoStraightToCoord. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- client: a ped goes 300 metres north, and takes a car if there is one
CreateThread(function()
    local here = GetEntityCoords(PlayerPedId())
    local ped = CreatePed(0, 's_m_x_di_privatesecurity_00', here + vector3(0.0, 3.0, 0.0), 0.0, true)
    TaskGoToCoordAnyMeans(ped, here + vector3(0.0, 300.0, 0.0), 1.0, 0)
end)
```

See also: TaskGoStraightToCoord, TaskGoToEntity
