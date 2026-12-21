---
name: GetVehicleWorldBounds
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# GetVehicleWorldBounds

Writes the two opposite corners of the vehicle's world-axis bounding box.

```lua
GetVehicleWorldBounds(vehicle: Vehicle): (vector3, vector3)
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

- `minimum` (vector3): World minimum coordinates. Reserve 16 bytes.
- `maximum` (vector3): World maximum coordinates. Reserve 16 bytes.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetVehicleWorldBounds(vehicle)
```
