---
name: SetAmmoInClip
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# SetAmmoInClip

Requests a clip count for a particular inventory weapon.

```lua
SetAmmoInClip(ped: Ped, guid: in<WeaponGuid>, rounds: integer): boolean
```

## Parameters

- `ped` (Ped): Ped who owns the weapon. Its inventory must be available.
- `guid` (in<WeaponGuid>): Pass all four words of the weapon instance ID. Each pair must contain at least one nonzero word.
- `rounds` (integer): Requested rounds, limited by clip capacity and available ammo. Avoid negative values. One path clamps them to zero while another can store them.

## Returns

False means lookup failed. Even after true, read the clip to check the actual count.

## Notes

Native contract only. A typed binding must provide the indirect argument and keep its storage alive during the call.

## Example

```lua
-- SetAmmoInClip requires typed storage for guid.
```

See also: GetMaxAmmo, GetMaxAmmoInClip, GetAmmoInClipByInventoryUid
