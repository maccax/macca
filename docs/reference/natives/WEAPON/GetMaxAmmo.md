---
name: GetMaxAmmo
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# GetMaxAmmo

Looks up the character's ammunition limit for a weapon definition.

```lua
GetMaxAmmo(ped: Ped, outMax: out<integer>, weaponHash: Hash): boolean
```

## Parameters

- `ped` (Ped): Ped whose ammo capacity is calculated. A missing ped can yield zero even on success.
- `outMax` (out<integer>): Provide a writable four-byte output. It stays unchanged if the definition is unknown. Keep the signed value. The calculation can pass through -1, whose meaning is unconfirmed.
- `weaponHash` (Hash): Weapon definition hash used to look up the ammo type.

## Returns

True means the definition was found and the output was written. Capacity may be zero.

## Notes

Native contract only. A typed binding must provide the indirect argument and keep its storage alive during the call.

## Example

```lua
-- GetMaxAmmo requires typed storage for outMax.
```

See also: GetMaxAmmoInClip, SetAmmoInClip, GetAmmoInClipByInventoryUid
