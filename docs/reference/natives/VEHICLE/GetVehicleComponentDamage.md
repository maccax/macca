---
name: GetVehicleComponentDamage
kind: native
category: VEHICLE
status: stable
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

The component's raw damage value, or 0 if missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleComponentDamage(GetVehiclePedIsUsing(PlayerPedId()), componentKey))
```
