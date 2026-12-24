---
name: RefillAmmoInCurrentPedWeapon
kind: native
category: WEAPON
status: stable
confidence: strong
---

# RefillAmmoInCurrentPedWeapon

Requests an ammunition refill for the character's current weapon.

```lua
RefillAmmoInCurrentPedWeapon(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.

## Returns

true when the current weapon is found and the refill operation is issued.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
print(RefillAmmoInCurrentPedWeapon(PlayerPedId()))
```

See also: IsPedWeaponReadyToShoot, MakePedReload, RemoveAllPedAmmo
