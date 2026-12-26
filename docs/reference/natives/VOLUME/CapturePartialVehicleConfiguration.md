---
name: CapturePartialVehicleConfiguration
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# CapturePartialVehicleConfiguration

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
