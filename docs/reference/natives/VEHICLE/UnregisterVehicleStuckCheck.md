---
name: UnregisterVehicleStuckCheck
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# UnregisterVehicleStuckCheck

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Removes all entries for the vehicle from the short list of those watched for being stuck.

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
