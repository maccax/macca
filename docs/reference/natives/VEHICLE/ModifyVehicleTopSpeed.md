---
name: ModifyVehicleTopSpeed
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# ModifyVehicleTopSpeed

Adjusts the vehicle’s top speed.

```lua
ModifyVehicleTopSpeed(vehicle: Vehicle, speedAdjustment: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `speedAdjustment` (number): Signed top-speed adjustment, clamped to [−99, 100]. Observed values include 0, -95, 60.

## Returns

No return value.

## Notes

Client only. The adjustment is clamped to −99 through 100. Zero is observed. The exact speed conversion remains unconfirmed.

See also: GetVehicleEstimatedMaxSpeed
