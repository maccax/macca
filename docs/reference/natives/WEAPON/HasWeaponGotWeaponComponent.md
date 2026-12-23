---
name: HasWeaponGotWeaponComponent
kind: native
category: WEAPON
status: stable
confidence: verified
---

# HasWeaponGotWeaponComponent

Tells whether the held weapon has a piece.

```lua
HasWeaponGotWeaponComponent(weaponObject: Entity, component: Hash): boolean
```

## Parameters

- `weaponObject` (Entity): The weapon held: GetCurrentPedWeaponEntityIndex(ped, 0).
- `component` (Hash): Name or hash of the piece.

## Returns

true when the weapon has this piece.

## Notes

Client only. Seen in game on 23/12/2026.

## Example

```lua
local weapon = GetCurrentPedWeaponEntityIndex(PlayerPedId(), 0)
local wanted = GetWeaponPresetComponents('weaponpreset_pistol_polymer_ambient_cashcity_01')
print(HasWeaponGotWeaponComponent(weapon, wanted[1]))
```

See also: GetWeaponObjectComponentHashes
