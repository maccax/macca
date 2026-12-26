---
name: IsPedArmed
kind: native
category: WEAPON
status: stable
confidence: verified
---

# IsPedArmed

Checks whether the ped is armed in one of the selected weapon classes.

```lua
IsPedArmed(ped: Ped, weaponFlags: uint32): boolean
```

## Parameters

- `ped` (Ped): Ped to act on or inspect. Use a current world ped handle.
- `weaponFlags` (uint32): Weapon class bitmask. 7 selects all three tested classes. Individual bits are not confirmed yet.

## Returns

true if the ped is armed in one of the selected weapon classes, otherwise false.

## Notes

Client only.

## Example

```lua
print(IsPedArmed(PlayerPedId(), 7))
```

See also: HasPedGotWeapon, GetPedCurrentHeldWeapon, IsPedInMeleeCombat, IsPedInCombat
