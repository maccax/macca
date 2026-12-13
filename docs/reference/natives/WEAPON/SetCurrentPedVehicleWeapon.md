---
name: SetCurrentPedVehicleWeapon
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# SetCurrentPedVehicleWeapon

Selects the vehicle weapon available to the character's current seat.

```lua
SetCurrentPedVehicleWeapon(ped: Ped, vehicleWeapon: Hash): boolean
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `vehicleWeapon` (Hash): Definition hash of a weapon supported by the vehicle seat. Zero requests clearing the selection when the seat supports it.

## Returns

true when the seat accepts the selection or the clear request.

## Notes

Client only.

See also: GetCurrentPedVehicleWeapon
