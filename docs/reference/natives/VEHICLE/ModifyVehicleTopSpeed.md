---
name: ModifyVehicleTopSpeed
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# ModifyVehicleTopSpeed

Adjusts the vehicle's top speed.

```lua
ModifyVehicleTopSpeed(vehicle: Vehicle, speedAdjustment: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `speedAdjustment` (number): Signed top-speed adjustment, clamped to [-99, 100]. Observed values include 0, -95, 60.

## Returns

No return value.

## Notes

Client only. The adjustment is clamped to -99 through 100. Zero is observed. The exact speed conversion remains unconfirmed. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ModifyVehicleTopSpeed(GetVehiclePedIsUsing(PlayerPedId()), 60.0)
```

See also: GetVehicleEstimatedMaxSpeed
