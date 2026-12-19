---
name: SetSirenWithNoDriver
kind: native
category: AUDIO
status: stable
confidence: strong
---

# SetSirenWithNoDriver

Controls whether a vehicle can use its siren without a driver.

```lua
SetSirenWithNoDriver(vehicle: Vehicle, enabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Handle of the vehicle whose audio behavior is affected.
- `enabled` (boolean): True enables the named behavior. False disables it. Observed examples include false, true.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetSirenWithNoDriver(GetVehiclePedIsUsing(PlayerPedId()), true)
```
