---
name: MakePedDropWeapon
kind: native
category: WEAPON
status: stable
confidence: verified
---

# MakePedDropWeapon

Makes a ped drop the weapon of one place of their body, in hand or put away.

```lua
MakePedDropWeapon(ped: Ped, dropOption: boolean = true, attachPoint: integer = 0, updatePrimary: boolean = false, processObject: boolean = false): Entity
```

## Parameters

- `ped` (Ped): Ped who carries the weapon.
- `dropOption` (boolean): Keep true: with false, the ped keeps an empty place where the weapon was.
- `attachPoint` (integer): Where the weapon is, 0 through 17: 0 in hand, 2 at the belt, 9 on the back.
- `updatePrimary` (boolean): Requests an additional equipment update after a successful drop from slot 0. false is observed.
- `processObject` (boolean): Applies additional processing to the created world object. false is observed. The visible difference is not confirmed yet.

## Returns

The weapon, now an object on the ground, or 0 when this place is empty.

## Notes

Client only. Seen in game on 23/12/2026. It works on the weapons that belong to the ped too. DeleteEntity on the object makes it disappear at once. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
-- Takes the pistol at the belt, without leaving it on the ground.
local dropped = MakePedDropWeapon(PlayerPedId(), true, 2)
if dropped ~= 0 then DeleteEntity(dropped) end
```

See also: RemoveWeaponFromPed, GetPedWeaponGuidAtAttachPoint, SetPedDropsInventoryWeapon, SetPedDropsWeaponsWhenDead
