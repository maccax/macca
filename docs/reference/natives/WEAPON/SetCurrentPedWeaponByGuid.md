---
name: SetCurrentPedWeaponByGuid
kind: native
category: WEAPON
status: experimental
confidence: probable
---

# SetCurrentPedWeaponByGuid

Selects a particular inventory weapon instance for a character.

```lua
SetCurrentPedWeaponByGuid(ped: Ped, guid: in<WeaponGuid>, equipNow: boolean, equipSlot: integer, alternateEquip: boolean, skipEligibility: boolean, equipMode: integer): void
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `guid` (in<WeaponGuid>): Identifier of one weapon instance in this character’s inventory. Pass the four words obtained for that instance.
- `equipNow` (boolean): Selects immediate presentation of the chosen weapon. false occurs in the observed selection by instance.
- `equipSlot` (integer): Equipment attachment index. Accepted indices on this path are 0, 1, 14, 15, 16 and 17.
- `alternateEquip` (boolean): true selects a separate equipment update path. false uses the ordinary slot update.
- `skipEligibility` (boolean): true skips one eligibility check for the instance. Other inventory checks still apply.
- `equipMode` (integer): Selection mode. Mode 1 can use a separate scheduling path. Mode 4 is observed. The remaining modes are unverified.

## Returns

No return value.

## Notes

Native contract only. A typed binding must provide the indirect argument and keep its storage alive during the call. An observed profile after the identifier is false, 0, false, false, 4.

## Example

```lua
-- SetCurrentPedWeaponByGuid requires typed storage for guid.
```

See also: GetPedWeaponGuidAtAttachPoint, RemoveWeaponFromPedByGuid, GetAmmoInPedWeaponFromGuid
