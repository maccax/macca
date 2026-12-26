---
name: TaskWanderInVolume
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskWanderInVolume

Lets the ped wander within a specified volume.

```lua
TaskWanderInVolume(ped: Ped, volumeId: integer, wanderTuning: number, pauseTuning: number, optionA: boolean = false): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `volumeId` (integer): Identifier of the volume to wander inside.
- `wanderTuning` (number): Numeric tuning value for this action. Its unit and limits are not confirmed yet.
- `pauseTuning` (number): Numeric tuning value for this action. Its unit and limits are not confirmed yet.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
TaskWanderInVolume(PlayerPedId(), zone, 1.0, 1.0, true)
```
