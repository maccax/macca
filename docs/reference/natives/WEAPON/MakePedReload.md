---
name: MakePedReload
kind: native
category: WEAPON
status: stable
confidence: strong
---

# MakePedReload

Requests a reload of the character's primary weapon.

```lua
MakePedReload(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.

## Returns

true when the reload request was accepted. Completion can occur later.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(MakePedReload(PlayerPedId()))
```

See also: IsPedWeaponReadyToShoot, RefillAmmoInCurrentPedWeapon, RemoveAllPedAmmo
