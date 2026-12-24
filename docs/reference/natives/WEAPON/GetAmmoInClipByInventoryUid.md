---
name: GetAmmoInClipByInventoryUid
kind: native
category: WEAPON
status: stable
confidence: strong
---

# GetAmmoInClipByInventoryUid

Reads the clip count for a specific inventory weapon.

```lua
GetAmmoInClipByInventoryUid(ped: Ped, guid: bytes[16]): (boolean, integer)
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `guid` (bytes[16]): Identifier of one weapon instance in this character's inventory. Pass the four words obtained for that instance.

## Returns

- `found` (boolean): True when the clip count was obtained.
- `outRounds` (integer): Number of rounds in the clip.

## Notes

Client only. Checked in game on 19/12/2026: 17 rounds in the pistol's magazine.

## Example

```lua
-- the rounds in the magazine of the weapon in hand
local held, guid = GetPedWeaponGuidAtAttachPoint(PlayerPedId(), 0, true)
local found, rounds = GetAmmoInClipByInventoryUid(PlayerPedId(), guid)
if held and found then print(rounds) end
```

See also: GetMaxAmmo, GetMaxAmmoInClip, SetAmmoInClip
