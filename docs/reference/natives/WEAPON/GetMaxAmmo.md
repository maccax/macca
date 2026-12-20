---
name: GetMaxAmmo
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetMaxAmmo

Looks up the character's ammunition limit for a weapon definition.

```lua
GetMaxAmmo(ped: Ped, weaponHash: Hash): (boolean, integer)
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

- `found` (boolean): True if the weapon definition exists. The limit may be zero.
- `outMax` (integer): Maximum ammunition for this weapon.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, outMax = GetMaxAmmo(PlayerPedId(), 'weaponspec_pistol_service_default')
print(found, outMax)
```

See also: GetMaxAmmoInClip, SetAmmoInClip, GetAmmoInClipByInventoryUid
