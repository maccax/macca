---
name: GetAmmoInClipByInventoryUid
kind: native
category: WEAPON
status: experimental
confidence: probable
---

# GetAmmoInClipByInventoryUid

Reads the clip count for a specific inventory weapon.

```lua
GetAmmoInClipByInventoryUid(ped: Ped, outRounds: out<integer>, guid: in<WeaponGuid>): boolean
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `outRounds` (out<integer>): Writable 32-bit destination for the number of rounds in the clip.
- `guid` (in<WeaponGuid>): Identifier of one weapon instance in this character’s inventory. Pass the four words obtained for that instance.

## Returns

true when the clip count was obtained.

## Notes

Native contract only. A typed binding must provide the indirect argument and keep its storage alive during the call.

## Example

```lua
-- GetAmmoInClipByInventoryUid requires typed storage for outRounds and guid.
```

See also: GetMaxAmmo, GetMaxAmmoInClip, SetAmmoInClip
