---
name: GetSelectedPedWeapon
kind: native
category: WEAPON
status: stable
confidence: strong
---

# GetSelectedPedWeapon

Returns the hash of the weapon in hand, or 0 for empty hands.

```lua
GetSelectedPedWeapon(ped: Ped): Hash
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.

## Returns

The hash of the weapon in hand, or 0 for empty hands.

## Notes

Client only.

## Example

```lua
local weapon = GetSelectedPedWeapon(PlayerPedId())
if weapon ~= 0 then print(weapon) end
```

See also: GetMaxAmmoInClip, SetPedAmmoByType, GiveWeapon, SetCurrentPedWeapon, IsPedArmed, HasPedGotWeapon, IsPedReloading, TimeSincePedLastShot
