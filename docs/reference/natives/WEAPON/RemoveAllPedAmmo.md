---
name: RemoveAllPedAmmo
kind: native
category: WEAPON
status: stable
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

Client only. The effect on rounds already loaded in each clip needs confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveAllPedAmmo(PlayerPedId())
```

See also: IsPedWeaponReadyToShoot, MakePedReload, RefillAmmoInCurrentPedWeapon
