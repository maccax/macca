---
name: GetVehicleSteerBias
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleSteerBias

Reads the steering input setting. Returns zero if it is absent.

```lua
GetVehicleSteerBias(vehicle: Vehicle): number
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

Reads the steering input setting. Returns zero if it is absent.

## Notes

Client only. Checked in game on 21/12/2026: 0.7 after SetVehicleSteerBias(vehicle, 0.7). Does nothing on a parked car nobody uses: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
print(GetVehicleSteerBias(GetVehiclePedIsUsing(PlayerPedId())))
```
