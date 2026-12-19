---
name: IsPedWeaponReadyToShoot
kind: native
category: WEAPON
status: stable
confidence: strong
---

# IsPedWeaponReadyToShoot

Checks whether the primary weapon is in its ready-to-shoot state.

```lua
IsPedWeaponReadyToShoot(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.

## Returns

true when the primary weapon exists and reports the ready state.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedWeaponReadyToShoot(PlayerPedId()))
```

See also: MakePedReload, RefillAmmoInCurrentPedWeapon, RemoveAllPedAmmo
