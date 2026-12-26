---
name: SetCurrentPedWeaponByGuid
kind: native
category: WEAPON
status: experimental
confidence: verified
---

# SetCurrentPedWeaponByGuid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Selects a particular inventory weapon instance for a character.

```lua
SetCurrentPedWeaponByGuid(ped: Ped, guid: bytes[16], equipNow: boolean, equipSlot: integer = 0, alternateEquip: boolean = false, skipEligibility: boolean = false, equipMode: integer): void
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `guid` (bytes[16]): Identifier of one weapon instance in this character's inventory. Pass the four words obtained for that instance.
- `equipNow` (boolean): Selects immediate presentation of the chosen weapon. false occurs in the observed selection by instance.
- `equipSlot` (integer): Equipment attachment index. Accepted indices on this path are 0, 1, 14, 15, 16 and 17.
- `alternateEquip` (boolean): True selects a separate equipment update path. false uses the ordinary slot update.
- `skipEligibility` (boolean): True skips one eligibility check for the instance. Other inventory checks still apply.
- `equipMode` (integer): Selection mode. Mode 1 can use a separate scheduling path. Mode 4 is observed. The remaining modes are unverified.

## Returns

No return value.

## Notes

An observed profile after the identifier is false, 0, false, false, 4.

See also: GetPedWeaponGuidAtAttachPoint, RemoveWeaponFromPedByGuid, GetAmmoInPedWeaponFromGuid
