---
name: GetVehiclePropSetSlotCount
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetVehiclePropSetSlotCount

Returns the capacity of eight prop set slots if the vehicle has the component, otherwise zero.

```lua
GetVehiclePropSetSlotCount(vehicle: Vehicle): uint32
```

## Parameters

- `vehicle` (Vehicle): Available vehicle or null handle.

## Returns

Returns the capacity of eight prop set slots if the vehicle has the component, otherwise zero.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehiclePropSetSlotCount(GetVehiclePedIsUsing(PlayerPedId())))
```
