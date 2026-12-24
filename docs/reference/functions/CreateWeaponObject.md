---
name: CreateWeaponObject
kind: function
category: WEAPON
status: stable
confidence: verified
---

# CreateWeaponObject

Lays a weapon in the world, built with the pieces you name: a wall of weapons, a shop, a prize.

```lua
CreateWeaponObject(weapon: Hash, x: number, y: number, z: number, components: Hash[]?): Object
```

## Parameters

- `weapon` (Hash): Name or hash of the weapon, from GetModelCatalog("weapons").
- `x` (number): X world coordinate. A vector3 can replace x, y and z.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate of its pivot.
- `components` (Hash[]?): Names or hashes of the pieces it is built with, 40 at most.

## Returns

The object, or 0 on failure (the reason in the F8 console).

## Notes

Client only, in a thread (CreateThread): it waits for the object. Tried in the game on 24/12/2026: the pieces of the list are on it as soon as the function returns. Without a list, the weapon is only its bare frame, which does not show: take the list of a preset (GetWeaponPresetComponents). The game leaves out the pieces of another weapon, and the F8 console says how many: a preset goes with its own weapon (weaponpreset_pistol_polymer_... with weaponspec_pistol_polymer_default), and HasWeaponGotWeaponComponent tells what it has. This player only sees it: create it in the script of each client. Nobody picks it up: give the weapon yourself (GiveWeaponToPed). It is an object like another: FreezeEntityPosition, SetEntityRotation, AttachEntityToEntity, DeleteEntity.

## Example

```lua
CreateThread(function()
    local pieces = GetWeaponPresetComponents('weaponpreset_pistol_polymer_ambient_cashcity_01')
    local weapon = CreateWeaponObject('weaponspec_pistol_polymer_default', GetEntityCoords(PlayerPedId()) + vector3(0.0, 1.0, 0.5), pieces)
    FreezeEntityPosition(weapon, true)
    Wait(10000)
    DeleteEntity(weapon)
end)
```

See also: CreateObject, GetWeaponPresetComponents, GetWeaponObjectComponentHashes, GiveWeaponToPed, DeleteEntity
