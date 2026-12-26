---
name: IsVehicleReversing
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsVehicleReversing

Detects likely reversing from motion or driving state.

```lua
IsVehicleReversing(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

True if the vehicle's motion or driving state suggests reversing.

## Notes

Client only. Checked in game on 21/12/2026: true for a car going backwards, false when stopped or going forwards.

## Example

```lua
print(IsVehicleReversing(GetVehiclePedIsUsing(PlayerPedId())))
```
