---
name: RemoveWeaponComponentsFromWeaponObject
kind: native
category: WEAPON
status: stable
confidence: verified
---

# RemoveWeaponComponentsFromWeaponObject

Takes several pieces off the weapon a ped holds, at once.

```lua
RemoveWeaponComponentsFromWeaponObject(weaponObject: Entity, components: Hash[]): boolean
```

## Parameters

- `weaponObject` (Entity): The weapon held: GetCurrentPedWeaponEntityIndex(ped, 0).
- `components` (Hash[]): Names or hashes of the pieces to take off, 40 at most.

## Returns

true when the game took the request, false without a weapon or with an empty list.

## Notes

Client only. Seen in game on 23/12/2026. The pieces last while the weapon is in hand: put away and drawn again, it has the pieces it was given with. To keep them, give them with the weapon (GiveWeaponToPed). The other players see them.

## Example

```lua
local weapon = GetCurrentPedWeaponEntityIndex(PlayerPedId(), 0)
local ok, pieces = GetWeaponObjectComponentHashes(weapon)
if ok then RemoveWeaponComponentsFromWeaponObject(weapon, { pieces[1] }) end
```

See also: GiveWeaponComponentsToWeaponObject, RemoveWeaponComponentFromWeaponObject, GetWeaponObjectComponentHashes
