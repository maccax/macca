---
name: GetWeaponFinishZones
kind: function
category: WEAPON
status: stable
confidence: verified
---

# GetWeaponFinishZones

Lists the parts of a weapon that can be painted.

```lua
GetWeaponFinishZones(weapon: Hash, language: string?): WeaponFinishZone[]
```

## Parameters

- `weapon` (Hash): Name or hash of the weapon, from GetModelCatalog("weapons").
- `language` (string?): "en" or "fr", for the labels. Without it: that of the player, English on the server.

## Returns

Array starting at 1. Each entry has name (metalprimary, metalsecondary, metaltertiary, metalinner, syntheticprimary, syntheticsecondary, wood or pattern: the camouflage) and label (its name to show). Empty for a weapon that cannot be painted.

## Notes

Client and server. 61 weapons can be painted. What a zone covers changes with the weapon: on the rifle of the example, metalprimary is the body, metalsecondary the magazine and metaltertiary the small parts; on a pistol, metalsecondary is the slide.

## Example

```lua
-- client: what can be painted on a rifle, and in how many ways
local rifle = 'weaponspec_autorifle_carbine_default'
for _, zone in ipairs(GetWeaponFinishZones(rifle)) do
    print(zone.label, #GetWeaponFinishes(rifle, zone.name))
end
```

See also: GetWeaponFinishes, GetWeaponComponents, GiveWeaponToPed
