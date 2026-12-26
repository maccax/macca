---
name: SetVehicleTintRgb
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# SetVehicleTintRgb

Applies a three-channel tint to the vehicle. The affected surface is not confirmed yet.

```lua
SetVehicleTintRgb(vehicle: Vehicle, red: uint32, green: uint32, blue: uint32): void
```

## Parameters

- `vehicle` (Vehicle): Live vehicle whose component or surface the operation accesses.
- `red` (uint32): Colour channel intensity, 0-255.
- `green` (uint32): Colour channel intensity, 0-255.
- `blue` (uint32): Colour channel intensity, 0-255.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleTintRgb(GetVehiclePedIsUsing(PlayerPedId()), 247, 86, 145)
```
