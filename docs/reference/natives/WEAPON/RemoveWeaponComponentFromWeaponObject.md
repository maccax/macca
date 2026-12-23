---
name: RemoveWeaponComponentFromWeaponObject
kind: native
category: WEAPON
status: stable
confidence: verified
---

# RemoveWeaponComponentFromWeaponObject

Takes one piece off the weapon a ped holds.

```lua
RemoveWeaponComponentFromWeaponObject(weaponObject: Entity, componentHash: Hash): boolean
```

## Parameters

- `weaponObject` (Entity): The weapon held: GetCurrentPedWeaponEntityIndex(ped, 0).
- `componentHash` (Hash): Name or hash of the piece.

## Returns

true when the game took the request.

## Notes

Client only. Seen in game on 23/12/2026. The pieces last while the weapon is in hand: put away and drawn again, it has the pieces it was given with. To keep them, give them with the weapon (GiveWeaponToPed). The other players see them.

## Example

```lua
local weapon = GetCurrentPedWeaponEntityIndex(PlayerPedId(), 0)
local ok, pieces = GetWeaponObjectComponentHashes(weapon)
if ok then RemoveWeaponComponentFromWeaponObject(weapon, pieces[1]) end
```

See also: RemoveWeaponComponentsFromWeaponObject, HasWeaponGotWeaponComponent
