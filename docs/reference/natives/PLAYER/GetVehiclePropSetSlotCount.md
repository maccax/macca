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

Client only. Tried in the game on 25/12/2026: 8 for almost every vehicle, 0 for nine of those tried, eight of which take their load all the same. It does not say what a vehicle accepts.

## Example

```lua
print(GetVehiclePropSetSlotCount(GetVehiclePedIsUsing(PlayerPedId())))
```

See also: AddPropSetForVehicle, GetVehiclePropSet
