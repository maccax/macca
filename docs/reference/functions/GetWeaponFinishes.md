---
name: GetWeaponFinishes
kind: function
category: WEAPON
status: stable
confidence: verified
---

# GetWeaponFinishes

Lists the colours, metals, woods and camouflages that go on one zone of a weapon.

```lua
GetWeaponFinishes(weapon: Hash, zone: string, language: string?): WeaponFinish[]
```

## Parameters

- `weapon` (Hash): Name or hash of the weapon, from GetModelCatalog("weapons").
- `zone` (string): A part of the weapon that can be painted, by its name in GetWeaponFinishZones: metalprimary, pattern...
- `language` (string?): "en" or "fr", for the labels. Without it: that of the player, English on the server.

## Returns

Array starting at 1, in the order of a shop: the colours from black to white then by hue, the metals, the woods, the camouflages. Each entry has hash (the piece to give), name (nil when only its hash is known), label (its name to show), kind (color, metal, wood or camouflage) and color ("#1f1f1f", to draw it: every colour has one, most woods too, else nil). Empty for a zone the weapon does not have.

## Notes

Client and server. 392 finishes: 192 colours, 41 metals, 30 woods and 129 camouflages. Give their hash with the other pieces of the weapon, to GiveWeaponToPed or CreateWeaponObject: the weapon keeps its own pieces. A finish paints one zone, so give one per zone to paint the whole weapon. A zone takes a metal and a colour together; of two of the same kind, the last one of the list shows.

## Example

```lua
-- client: a rifle in black metal
local rifle, black = 'weaponspec_autorifle_carbine_default', nil
for _, finish in ipairs(GetWeaponFinishes(rifle, 'metalprimary')) do
    if finish.kind == 'metal' then
        print(finish.label)
        black = black or finish.hash
    end
end
GiveWeaponToPed(PlayerPedId(), rifle, 60, false, true, { black })
```

See also: GetWeaponFinishZones, GetWeaponComponents, GiveWeaponToPed, CreateWeaponObject
