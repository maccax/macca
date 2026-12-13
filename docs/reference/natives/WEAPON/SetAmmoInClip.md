---
name: SetAmmoInClip
kind: native
category: WEAPON
status: experimental
confidence: probable
---

# SetAmmoInClip

Requests a clip count for a particular inventory weapon.

```lua
SetAmmoInClip(ped: Ped, guid: in<WeaponGuid>, rounds: integer): boolean
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `guid` (in<WeaponGuid>): Identifier of one weapon instance in this character’s inventory. Pass the four words obtained for that instance.
- `rounds` (integer): Requested number of rounds in the clip. Use a nonnegative count. Capacity and available ammunition can limit it.

## Returns

true when the update succeeds. Read the clip again for the applied count.

## Notes

Native contract only. A typed binding must provide the indirect argument and keep its storage alive during the call.

## Example

```lua
-- SetAmmoInClip requires typed storage for guid.
```

See also: GetMaxAmmo, GetMaxAmmoInClip, GetAmmoInClipByInventoryUid
