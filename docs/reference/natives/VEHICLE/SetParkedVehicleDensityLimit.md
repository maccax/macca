---
name: SetParkedVehicleDensityLimit
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetParkedVehicleDensityLimit

Sets the persistent density cap for parked vehicles.

```lua
SetParkedVehicleDensityLimit(maximum: number): void
```

## Parameters

- `maximum` (number): Persistent density cap as a fraction. 1.0 restores the normal cap.

## Returns

No return value.

## Notes

Client only. The cap persists across frames until changed or cleared.

## Example

```lua
SetParkedVehicleDensityLimit(0.5)
```

See also: ClearVehicleDensityLimits, SetAmbientVehicleDensityLimit
