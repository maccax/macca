---
name: ResetVehicleLightGroup
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# ResetVehicleLightGroup

Gives a group of lights back to the game, after SetVehicleLightGroupOn.

```lua
ResetVehicleLightGroup(vehicle: Vehicle, group: Hash): void
```

## Parameters

- `vehicle` (Vehicle): The vehicle.
- `group` (Hash): The group of lights: 0x7A890C87 neons, 0xE3A0BAC9 high beams, 0xBD3F844B roof lights, 0x3A6B40DB auxiliary lights, 0x9A7EC23C fog lights, 0x964DEABD lights off.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what the lights then do is not clear yet for the high beams and lights off.

## Example

```lua
-- the game decides again when the neons are lit
ResetVehicleLightGroup(GetVehiclePedIsUsing(PlayerPedId()), 0x7A890C87)
```

See also: SetVehicleLightGroupOn, IsVehicleLightGroupOn
