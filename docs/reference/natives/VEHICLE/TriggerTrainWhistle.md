---
name: TriggerTrainWhistle
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# TriggerTrainWhistle

Requests a train whistle signal.

```lua
TriggerTrainWhistle(vehicle: Vehicle, whistleId: integer, optionA: boolean = false, optionB: boolean = false): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `whistleId` (integer): Selector for the train whistle sound or pattern.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.
- `optionB` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
TriggerTrainWhistle(GetVehiclePedIsUsing(PlayerPedId()), 0, true, true)
```
