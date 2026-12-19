---
name: GetCurrentPedVehicleWeapon
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetCurrentPedVehicleWeapon

Looks up the vehicle weapon selected for the character's seat.

```lua
GetCurrentPedVehicleWeapon(ped: Ped): (boolean, Hash)
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.

## Returns

- `found` (boolean): True when a vehicle weapon hash was written.
- `outWeapon` (Hash): Selected weapon hash.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, outWeapon = GetCurrentPedVehicleWeapon(PlayerPedId())
print(found, outWeapon)
```

See also: SetCurrentPedVehicleWeapon
