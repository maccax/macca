---
name: RemoveAllPedAmmo
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# RemoveAllPedAmmo

Removes the character's ammunition through an inventory operation.

```lua
RemoveAllPedAmmo(ped: Ped): void
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.

## Returns

No return value.

## Notes

Client only. The effect on rounds already loaded in each clip needs confirmation.

See also: IsPedWeaponReadyToShoot, MakePedReload, RefillAmmoInCurrentPedWeapon
