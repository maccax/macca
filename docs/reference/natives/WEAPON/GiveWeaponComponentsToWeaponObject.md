---
name: GiveWeaponComponentsToWeaponObject
kind: native
category: WEAPON
status: stable
confidence: verified
---

# GiveWeaponComponentsToWeaponObject

Puts pieces on the weapon a ped holds, at once: barrel, magazine, sight, grip, finish...

```lua
GiveWeaponComponentsToWeaponObject(weaponObject: Entity, components: Hash[]): boolean
```

## Parameters

- `weaponObject` (Entity): The weapon held: GetCurrentPedWeaponEntityIndex(ped, 0).
- `components` (Hash[]): Names or hashes of pieces, 40 at most. The game leaves out the unknown ones and those that do not fit this weapon.

## Returns

true when the game took the request, false without a weapon or with an empty list.

## Notes

Client only. Seen in game on 23/12/2026. The game does not take off everything a new piece replaces: take the old pieces off first (RemoveWeaponComponentsFromWeaponObject), on the same frame. A preset with one piece is a whole look, which the game unfolds: the weapon then lists other pieces than the one asked for. The pieces last while the weapon is in hand: put away and drawn again, it has the pieces it was given with. To keep them, give them with the weapon (GiveWeaponToPed). The other players see them.

## Example

```lua
local weapon = GetCurrentPedWeaponEntityIndex(PlayerPedId(), 0)
local ok, old = GetWeaponObjectComponentHashes(weapon)
if ok then RemoveWeaponComponentsFromWeaponObject(weapon, old) end
GiveWeaponComponentsToWeaponObject(weapon, GetWeaponPresetComponents('weaponpreset_pistol_polymer_ambient_cashcity_01'))
```

See also: RemoveWeaponComponentsFromWeaponObject, GetWeaponPresetComponents, GetCurrentPedWeaponEntityIndex, GiveWeaponToPed
