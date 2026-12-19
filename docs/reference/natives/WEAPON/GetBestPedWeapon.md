---
name: GetBestPedWeapon
kind: native
category: WEAPON
status: stable
confidence: strong
---

# GetBestPedWeapon

Ranks eligible weapons in the character's inventory and returns the selected definition.

```lua
GetBestPedWeapon(ped: Ped, ignoreEmptyAmmo: boolean): Hash
```

## Parameters

- `ped` (Ped): Character whose equipment or state is being inspected or changed.
- `ignoreEmptyAmmo` (boolean): true allows candidates with an empty ammunition reserve to pass the ammunition check. false applies the check for weapons using limited ammunition.

## Returns

Selected weapon hash, or 0 when no weapon was selected.

## Notes

Client only. The inventory search mode is fixed to 1. The ammunition switch supports both settings. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetBestPedWeapon(PlayerPedId(), true))
```

See also: GetBestPedWeaponInGroup, GetBestPedWeaponInInventory, GetBestPedShortarmGuid
