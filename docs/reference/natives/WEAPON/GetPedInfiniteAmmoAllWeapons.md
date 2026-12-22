---
name: GetPedInfiniteAmmoAllWeapons
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetPedInfiniteAmmoAllWeapons

Checks whether the ped has unlimited ammo for all weapons.

```lua
GetPedInfiniteAmmoAllWeapons(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Handle of an existing ped.

## Returns

Checks whether the ped has unlimited ammo for all weapons.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedInfiniteAmmoAllWeapons(PlayerPedId()))
```
