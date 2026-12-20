---
name: TaskGoStraightToCoord
kind: function
category: TASK
status: stable
confidence: verified
---

# TaskGoStraightToCoord

Makes a ped walk straight to a place.

```lua
TaskGoStraightToCoord(ped: Ped, x: number, y: number, z: number, speed?: number, timeout?: integer, heading?: number, slide?: number): void
```

## Parameters

- `ped` (Ped): The ped.
- `x` (number): X world coordinate.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate.
- `speed` (number): 1.0 walks, 2.0 and more runs.
- `timeout` (integer): Milliseconds before giving up, -1: never.
- `heading` (number): Heading at the end, in degrees; 40000.0: any.
- `slide` (number): How close is close enough, in metres.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
TaskGoStraightToCoord(ped, 120.0, -40.0, 8.0, 1.0, 10000, 90.0, 0.5)
```

See also: TaskGoToCoordAnyMeans, ClearPedTasks
