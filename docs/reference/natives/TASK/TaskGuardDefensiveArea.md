---
name: TaskGuardDefensiveArea
kind: native
category: TASK
status: stable
confidence: verified
---

# TaskGuardDefensiveArea

Assigns a ped to guard a volume from a position with a given heading.

```lua
TaskGuardDefensiveArea(ped: Ped, volumeId: integer, position: vector3, heading: number, patrolProximity: number = 10, durationMs: integer = -1): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `volumeId` (integer): Handle of the volume to guard.
- `position` (vector3): Guard position in world coordinates.
- `heading` (number): Guard heading normalized by the engine.
- `patrolProximity` (number): Likely patrol distance around the guard post.
- `durationMs` (integer): Positive duration in milliseconds or -1 for no time limit.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
TaskGuardDefensiveArea(PlayerPedId(), zone, GetEntityCoords(PlayerPedId()), 1.0)
```
