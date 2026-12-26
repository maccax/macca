---
name: GetVehicleComponentDamageRatio
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# GetVehicleComponentDamageRatio

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns damage as a fraction of the part threshold, clamped to 0-1. An unknown part returns 0.

```lua
GetVehicleComponentDamageRatio(vehicle: Vehicle, componentKey: Hash): number
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `componentKey` (Hash): Key of a component fitted to this model.

## Returns

Returns damage as a fraction of the part threshold, clamped to 0-1. An unknown part returns 0.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetVehicleComponentDamageRatio(vehicle, componentKey)
```
