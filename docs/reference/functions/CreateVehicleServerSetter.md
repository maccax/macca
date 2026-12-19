---
name: CreateVehicleServerSetter
kind: function
category: VEHICLE
status: stable
confidence: verified
---

# CreateVehicleServerSetter

Creates a vehicle on the server, that belongs to no one until a player drives it.

```lua
CreateVehicleServerSetter(model: Hash, vehicleType: string, x: number, y: number, z: number, heading: number = 0): Vehicle
```

## Parameters

- `model` (Hash): Model name or its hash.
- `vehicleType` (string): Accepted for compatibility: the kind of vehicle comes from its model.
- `x` (number): X world coordinate. A vector3 can replace x, y and z.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate, close to the ground.
- `heading` (number): Heading in degrees. Default is 0.

## Returns

The vehicle; an error when the model is not a vehicle.

## Notes

Server only. The same as CreateVehicle on the server, with the vehicle type.

## Example

```lua
local car = CreateVehicleServerSetter("akane", "automobile", vector3(-2031.6, -5686.0, 3.0), 90.0)
print(car, GetEntityCoords(car))
```

See also: CreateVehicle, DeleteEntity, GetAllVehicles
