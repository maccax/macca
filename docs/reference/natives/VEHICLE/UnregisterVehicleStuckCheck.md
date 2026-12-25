---
name: UnregisterVehicleStuckCheck
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# UnregisterVehicleStuckCheck

Removes all entries for the vehicle from the short stuck check list.

```lua
UnregisterVehicleStuckCheck(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
UnregisterVehicleStuckCheck(GetVehiclePedIsUsing(PlayerPedId()))
```
