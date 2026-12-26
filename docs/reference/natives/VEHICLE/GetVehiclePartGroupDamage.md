---
name: GetVehiclePartGroupDamage
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# GetVehiclePartGroupDamage

Returns damage for the named vehicle part group. A missing vehicle or component yields zero. For the engine group this is the complement of engine health.

```lua
GetVehiclePartGroupDamage(vehicle: Vehicle, partGroupHash: Hash): number
```

## Parameters

- `vehicle` (Vehicle): Vehicle whose component is accessed.
- `partGroupHash` (Hash): 32-bit name hash. Seen in the game: Windows (0xBF7DCC43), 1970334199.

## Returns

Single-precision number. Its unit is not confirmed yet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehiclePartGroupDamage(GetVehiclePedIsUsing(PlayerPedId()), partGroupHash))
```
