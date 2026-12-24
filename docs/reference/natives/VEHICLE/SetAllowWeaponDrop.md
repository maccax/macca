---
name: SetAllowWeaponDrop
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetAllowWeaponDrop

Blocks or unblocks dropping a specific weapon for this ped.

```lua
SetAllowWeaponDrop(ped: Ped, weaponHash: Hash, allowed: boolean): void
```

## Parameters

- `ped` (Ped): Ped to use.
- `weaponHash` (Hash): Nonzero weapon hash.
- `allowed` (boolean): False blocks drops for this weapon. True removes this specific restriction.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAllowWeaponDrop(PlayerPedId(), 'weaponspec_pistol_service_default', true)
```
