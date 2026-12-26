---
name: IsVehicleIndicatorLightOn
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsVehicleIndicatorLightOn

Checks whether the selected turn signal group is active.

```lua
IsVehicleIndicatorLightOn(vehicle: Vehicle, side: boolean): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `side` (boolean): Same side as the turn signal control. Side order is not confirmed yet.

## Returns

Checks whether the selected turn signal group is active.

## Notes

Client only. Checked in game on 21/12/2026: true on the side lit by SetVehicleIndicatorLights, false on the other.

## Example

```lua
print(IsVehicleIndicatorLightOn(GetVehiclePedIsUsing(PlayerPedId()), true))
```
