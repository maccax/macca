---
name: TaskTurnToFaceClosestPed
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskTurnToFaceClosestPed

Looks for a ped to face. The first radius applies to new candidates and the second to the current target. The last argument is a filter mask.

```lua
TaskTurnToFaceClosestPed(ped: Ped, searchRadius: number, currentTargetRadius: number, targetFlags: uint32): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `searchRadius` (number): The search radius, in metres.
- `currentTargetRadius` (number): The radius kept for the current target, in metres.
- `targetFlags` (uint32): The peds accepted, as flags (8 bits).

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TaskTurnToFaceClosestPed(ped, searchRadius, currentTargetRadius, targetFlags)
```
