---
name: GetWeaponObjectFromPed
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetWeaponObjectFromPed

Takes the weapon out of the hand of a ped and gives it as an object: the ped drops it, as in the previous game.

```lua
GetWeaponObjectFromPed(ped: Ped): Entity
```

## Parameters

- `ped` (Ped): Ped who holds a weapon.

## Returns

The weapon, now an object of the world, or 0.

## Notes

Client only. Seen in game on 23/12/2026. To read the weapon in hand without dropping it: GetCurrentPedWeaponEntityIndex(ped, 0). Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
local dropped = GetWeaponObjectFromPed(PlayerPedId())
```

See also: GetCurrentPedWeaponEntityIndex, HasPedGotWeapon
