---
name: EnableStallWarningSounds
kind: native
category: AUDIO
status: stable
confidence: strong
---

# EnableStallWarningSounds

Switches aircraft stall warning sounds on or off for the vehicle.

```lua
EnableStallWarningSounds(vehicle: Vehicle, enabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Handle of the vehicle whose audio behavior is affected.
- `enabled` (boolean): True enables the named behavior. False disables it.

## Returns

No direct return value.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
EnableStallWarningSounds(GetVehiclePedIsUsing(PlayerPedId()), true)
```
