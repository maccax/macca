---
name: SetNitrousLevel
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# SetNitrousLevel

Sets the remaining nitrous charge as a fraction of the vehicle's nitrous capacity.

```lua
SetNitrousLevel(vehicle: Vehicle, nitrousFraction: number): void
```

## Parameters

- `vehicle` (Vehicle): Live vehicle whose component or surface the operation accesses.
- `nitrousFraction` (number): Charge as a fraction of rated capacity. 1.0 refills the charge. No clamp was established.

## Returns

No return value.

## Notes

Client only.

See also: SetVehicleMod, HasNitrous
