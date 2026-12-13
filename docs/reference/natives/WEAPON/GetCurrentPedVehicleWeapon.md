---
name: GetCurrentPedVehicleWeapon
kind: native
category: WEAPON
status: experimental
confidence: probable
---

# GetCurrentPedVehicleWeapon

Looks up the vehicle weapon selected for the character's seat.

```lua
GetCurrentPedVehicleWeapon(ped: Ped, outWeapon: out<Hash>): boolean
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `outWeapon` (out<Hash>): Writable 32-bit destination for the weapon definition hash.

## Returns

true when a vehicle weapon hash was written.

## Notes

Native contract only. A typed binding must provide the indirect argument and keep its storage alive during the call.

## Example

```lua
-- GetCurrentPedVehicleWeapon requires typed storage for outWeapon.
```

See also: SetCurrentPedVehicleWeapon
