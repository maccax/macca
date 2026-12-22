---
name: CapturePartialVehicleConfiguration
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# CapturePartialVehicleConfiguration

Requests a partial vehicle configuration capture. Returns zero for an invalid vehicle.

```lua
CapturePartialVehicleConfiguration(vehicleLive: Vehicle): uint32
```

## Parameters

- `vehicleLive` (Vehicle): Valid loaded vehicle.

## Returns

Requests a partial vehicle configuration capture. Returns zero for an invalid vehicle.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
CapturePartialVehicleConfiguration(vehicleLive)
```
