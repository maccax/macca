---
name: StartVehicleHornPattern
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# StartVehicleHornPattern

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Asks the vehicle to sound the selected horn pattern.

```lua
StartVehicleHornPattern(vehicle: Vehicle, pattern: Hash): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `pattern` (Hash): Hash of a valid horn pattern.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- pattern: hash of a valid horn pattern
StartVehicleHornPattern(GetVehiclePedIsUsing(PlayerPedId()), pattern)
```
