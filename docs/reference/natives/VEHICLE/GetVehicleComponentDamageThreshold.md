---
name: GetVehicleComponentDamageThreshold
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# GetVehicleComponentDamageThreshold

Returns the part damage threshold, or zero if the part cannot be found.

```lua
GetVehicleComponentDamageThreshold(vehicle: Vehicle, componentKey: Hash): number
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `componentKey` (Hash): Key of a component fitted to this model.

## Returns

Returns the part damage threshold, or zero if the part cannot be found.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetVehicleComponentDamageThreshold(vehicle, componentKey)
```
