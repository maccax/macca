---
name: CapturePartialVehicleConfiguration
kind: native
category: VOLUME
status: stable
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

The partial configuration capture request result, or 0 for an invalid vehicle.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CapturePartialVehicleConfiguration(GetVehiclePedIsUsing(PlayerPedId())))
```
