---
name: GetVehicleTrailerVehicle
kind: native
category: VEHICLE
status: experimental
confidence: guess
---

# GetVehicleTrailerVehicle

Writes the trailer attached to the towing vehicle and reports whether it was found.

```lua
GetVehicleTrailerVehicle(vehicle: Vehicle, trailerOut: out<Vehicle>): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `trailerOut` (out<Vehicle>): Writable output for the trailer reference.

## Returns

true when the operation reports success, otherwise false.

## Notes

Client only. No Lua binding for this reference layout.

## Example

```lua
-- GetVehicleTrailerVehicle requires a typed binding for reference arguments.
```
