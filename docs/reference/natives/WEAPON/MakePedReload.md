---
name: MakePedReload
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# MakePedReload

Requests a reload of the character’s primary weapon.

```lua
MakePedReload(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.

## Returns

true when the reload request was accepted. Completion can occur later.

## Notes

Client only.

See also: IsPedWeaponReadyToShoot, RefillAmmoInCurrentPedWeapon, RemoveAllPedAmmo
