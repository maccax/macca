---
name: SetVehicleLightGroupOn
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleLightGroupOn

Lights or turns off a group of lights of a vehicle, whatever the game would do: the neons with the engine off, for example.

```lua
SetVehicleLightGroupOn(vehicle: Vehicle, group: Hash, on: boolean): void
```

## Parameters

- `vehicle` (Vehicle): The vehicle.
- `group` (Hash): The group of lights: 0x7A890C87 neons, 0xE3A0BAC9 high beams, 0xBD3F844B roof lights, 0x3A6B40DB auxiliary lights, 0x9A7EC23C fog lights, 0x964DEABD lights off.
- `on` (boolean): true lights the group, false turns it off.

## Returns

No return value.

## Notes

Client only. Seen in game on 21/12/2026 with the neons only; the other groups come from the garage of the game and are not tried one by one. It stays so until ResetVehicleLightGroup.

## Example

```lua
-- The neons must be fitted on the vehicle first.
SetVehicleLightGroupOn(GetVehiclePedIsUsing(PlayerPedId()), 0x7A890C87, true)
```

See also: IsVehicleLightGroupOn, ResetVehicleLightGroup, SetVehicleLights
