---
name: GetDefaultUnarmedWeaponHash
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetDefaultUnarmedWeaponHash

Gives the bare hands of a ped, a weapon like the others for the game.

```lua
GetDefaultUnarmedWeaponHash(ped: Ped): Hash
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.

## Returns

The hash of weaponspec_unarmed_default, 0x5595784F, or 0 while the ped is knocked out.

## Notes

Client only. Seen in game on 23/12/2026. Its name works everywhere, also on a ped who is knocked out: SetCurrentPedWeapon(ped, 'weaponspec_unarmed_default', true).

## Example

```lua
-- Puts the weapon away.
local me = PlayerPedId()
SetCurrentPedWeapon(me, GetDefaultUnarmedWeaponHash(me), true)
```

See also: GetPedCurrentHeldWeapon, IsWeaponValid
