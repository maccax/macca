---
name: GetVehicleModEntryCollections
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehicleModEntryCollections

Retrieves two collections for a vehicle modification. Returns true if either collection contains data.

```lua
GetVehicleModEntryCollections(vehicle: Vehicle, modKey: integer): (boolean, int64, int64)
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose component is accessed.
- `modKey` (integer): Key in the vehicle modification registry.

## Returns

- `any` (boolean): True when either collection holds something.
- `first` (int64): The first collection.
- `second` (int64): The second one.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local any, first, second = GetVehicleModEntryCollections(GetVehiclePedIsUsing(PlayerPedId()), 0)
print(any, first, second)
```
