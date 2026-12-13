---
name: RefillAmmoInCurrentPedWeapon
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# RefillAmmoInCurrentPedWeapon

Requests an ammunition refill for the character’s current weapon.

```lua
RefillAmmoInCurrentPedWeapon(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.

## Returns

true when the current weapon is found and the refill operation is issued.

## Notes

Client only.

See also: IsPedWeaponReadyToShoot, MakePedReload, RemoveAllPedAmmo
