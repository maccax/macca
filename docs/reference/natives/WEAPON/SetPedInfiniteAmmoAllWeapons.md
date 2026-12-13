---
name: SetPedInfiniteAmmoAllWeapons
kind: native
category: WEAPON
status: stable
confidence: verified
---

# SetPedInfiniteAmmoAllWeapons

Toggles unlimited ammunition across the ped's weapons.

```lua
SetPedInfiniteAmmoAllWeapons(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `enabled` (boolean): true enables the stated behaviour, false disables it.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetPedInfiniteAmmoAllWeapons(PlayerPedId(), true)
```

See also: SetPedInfiniteAmmoClip, SetPedInfiniteAmmo
