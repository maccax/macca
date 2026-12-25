---
name: GetWeaponComponents
kind: function
category: WEAPON
status: stable
confidence: verified
---

# GetWeaponComponents

Lists the pieces that go on a weapon: what a gunsmith needs.

```lua
GetWeaponComponents(weapon: Hash, language: string?): WeaponComponent[]
```

## Parameters

- `weapon` (Hash): Name or hash of the weapon, from GetModelCatalog("weapons").
- `language` (string?): "en" or "fr", for the labels. Without it: that of the player, English on the server.

## Returns

Array starting at 1, slot by slot, the original piece of each slot first. Each entry has hash, name (nil when only its hash is known), label (its name to show), slot (barrel, frame, grip, magazine, muzzle, sight, stock..., or whole: a complete look on its own) and original (true: the weapon comes with it). needs, on 62 of them, is a list of names: the piece only shows with one of those on the weapon, like a flashlight that wants a handguard with rails. Empty for a weapon without pieces, like a bat.

## Notes

Client and server. 59 weapons have pieces, 1,590 in all, and a weapon holds one per slot. 130 more, on the slot whole, are complete looks named by the game, such as "Raul's Heist 556": give one alone, the game unfolds it. Give them to GiveWeaponToPed or CreateWeaponObject: the slots you do not name keep their original piece. To leave a slot empty, give the whole weapon, frame included, without that piece.

## Example

```lua
-- client: the silencers that go on the pistol, and the pistol with the first one
local pistol, silencer = 'weaponspec_pistol_service_default', nil
for _, part in ipairs(GetWeaponComponents(pistol)) do
    if part.slot == 'muzzle' and part.name and part.name:find('suppressor') then
        print(part.label)
        silencer = silencer or part.hash
    end
end
GiveWeaponToPed(PlayerPedId(), pistol, 60, false, true, { silencer })
```

See also: GetWeaponFinishes, GiveWeaponToPed, CreateWeaponObject, GetWeaponPresetComponents, GetModelCatalog
