---
name: GetWeaponPresetComponents
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GetWeaponPresetComponents

Lists the pieces of a weapon preset of the game: the weapon as a character, a gang or a mission carries it.

```lua
GetWeaponPresetComponents(preset: Hash): Hash[]
```

## Parameters

- `preset` (Hash): Name or hash of a preset, for example weaponpreset_autorifle_carbine_character_raul_02.

## Returns

- `components` (Hash[]): The hashes of its pieces. Empty when the preset is unknown or has none.

## Notes

Client only. Seen in game on 23/12/2026. 181 of the 231 presets have pieces, 22 at most. A preset is not a weapon: give the weapon of the same family. The names: [weapon-presets.md](../../weapon-presets.md).

## Example

```lua
local pieces = GetWeaponPresetComponents('weaponpreset_pistol_polymer_ambient_cashcity_01')
GiveWeaponToPed(PlayerPedId(), 'weaponspec_pistol_polymer_default', 60, false, true, pieces)
```

See also: GiveWeaponToPed, GiveWeaponComponentsToWeaponObject, GetWeaponObjectComponentHashes
