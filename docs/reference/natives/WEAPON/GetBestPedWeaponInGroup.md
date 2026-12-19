---
name: GetBestPedWeaponInGroup
kind: native
category: WEAPON
status: stable
confidence: strong
---

# GetBestPedWeaponInGroup

Selects an eligible weapon from a particular weapon group.

```lua
GetBestPedWeaponInGroup(ped: Ped, groupHash: Hash, ignoreEmptyAmmo: boolean): Hash
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `groupHash` (Hash): Weapon group to search. GetWeapontypeGroup supplies a group. GROUP_PISTOL (0x18D5FA97) identifies pistols.
- `ignoreEmptyAmmo` (boolean): true allows candidates with an empty ammunition reserve to pass the ammunition check. false applies the check for weapons using limited ammunition.

## Returns

Definition hash of the selected weapon, or 0 if no candidate is found.

## Notes

Client only. The inventory search mode is fixed to 1. The known pistol-group profile allows an empty ammunition reserve. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetBestPedWeaponInGroup(PlayerPedId(), groupHash, true))
```

See also: GetBestPedWeapon, GetBestPedWeaponInInventory, GetBestPedShortarmGuid
