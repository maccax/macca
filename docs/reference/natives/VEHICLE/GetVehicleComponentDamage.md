---
name: GetVehicleComponentDamage
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# GetVehicleComponentDamage

Reads raw damage for a component, or zero when missing.

```lua
GetVehicleComponentDamage(vehicle: Vehicle, componentKey: Hash): number
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `componentKey` (Hash): Vehicle damage component key.

## Returns

Reads raw damage for a component, or zero when missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- componentKey: vehicle damage component key
print(GetVehicleComponentDamage(GetVehiclePedIsUsing(PlayerPedId()), componentKey))
```
