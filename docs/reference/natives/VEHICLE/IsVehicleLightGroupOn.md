---
name: IsVehicleLightGroupOn
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsVehicleLightGroupOn

Tells whether a group of lights of a vehicle is lit.

```lua
IsVehicleLightGroupOn(vehicle: Vehicle, group: Hash): boolean
```

## Parameters

- `vehicle` (Vehicle): The vehicle.
- `group` (Hash): The group of lights: 0x7A890C87 neons, 0xE3A0BAC9 high beams, 0xBD3F844B roof lights, 0x3A6B40DB auxiliary lights, 0x9A7EC23C fog lights, 0x964DEABD lights off.

## Returns

true when the group is lit.

## Notes

Client only. Seen in game on 21/12/2026 with the neons only; the other groups come from the garage of the game and are not tried one by one.

## Example

```lua
if IsVehicleLightGroupOn(GetVehiclePedIsUsing(PlayerPedId()), 0x7A890C87) then print('neons on') end
```

See also: SetVehicleLightGroupOn, ResetVehicleLightGroup
