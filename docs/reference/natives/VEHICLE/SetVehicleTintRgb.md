---
name: SetVehicleTintRgb
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# SetVehicleTintRgb

Applies a three-channel tint to the vehicle. The affected surface is unconfirmed.

```lua
SetVehicleTintRgb(vehicle: Vehicle, red: uint32, green: uint32, blue: uint32): void
```

## Parameters

- `vehicle` (Vehicle): Live vehicle whose component or surface the operation accesses.
- `red` (uint32): Colour channel intensity, 0 to 255.
- `green` (uint32): Colour channel intensity, 0 to 255.
- `blue` (uint32): Colour channel intensity, 0 to 255.

## Returns

No return value.
