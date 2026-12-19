---
name: SetVehicleTyreFixed
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleTyreFixed

Selects a vehicle component through a lookup table and clears state on that component. Only the low byte selects the entry. This may repair a tyre.

```lua
SetVehicleTyreFixed(vehicle: Vehicle, componentIndex: uint32): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose component is accessed.
- `componentIndex` (uint32): Selects the component. Unsigned integer input. Its valid application range is unresolved.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleTyreFixed(GetVehiclePedIsUsing(PlayerPedId()), 0)
```
