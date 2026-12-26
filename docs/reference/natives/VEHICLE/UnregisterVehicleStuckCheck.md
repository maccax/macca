---
name: UnregisterVehicleStuckCheck
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# UnregisterVehicleStuckCheck

Removes all entries for the vehicle from the short list of those watched for being stuck.

```lua
UnregisterVehicleStuckCheck(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UnregisterVehicleStuckCheck(GetVehiclePedIsUsing(PlayerPedId()))
```
