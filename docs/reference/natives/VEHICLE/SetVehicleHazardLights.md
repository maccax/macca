---
name: SetVehicleHazardLights
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# SetVehicleHazardLights

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Switches both turn signals on or off together.

```lua
SetVehicleHazardLights(vehicle: Vehicle, enabled: boolean): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `enabled` (boolean): True enables it. False disables it.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- both turn signals of the car of the player
SetVehicleHazardLights(GetVehiclePedIsUsing(PlayerPedId()), true)
```
