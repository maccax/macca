---
name: GetMaxAmmo
kind: native
category: WEAPON
status: experimental
confidence: probable
---

# GetMaxAmmo

Looks up the character’s ammunition limit for a weapon definition.

```lua
GetMaxAmmo(ped: Ped, outMax: out<integer>, weaponHash: Hash): boolean
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `outMax` (out<integer>): Writable 32-bit destination for the maximum number of rounds.
- `weaponHash` (Hash): Weapon definition name or hash, for example weaponspec_autorifle_special_default.

## Returns

true when the weapon resolves and the maximum was written. The maximum can be zero.

## Notes

Native contract only. A typed binding must provide the indirect argument and keep its storage alive during the call.

## Example

```lua
-- GetMaxAmmo requires typed storage for outMax.
```

See also: GetMaxAmmoInClip, SetAmmoInClip, GetAmmoInClipByInventoryUid
