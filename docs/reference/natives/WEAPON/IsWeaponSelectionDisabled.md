---
name: IsWeaponSelectionDisabled
kind: native
category: WEAPON
status: stable
confidence: verified
---

# IsWeaponSelectionDisabled

Checks whether weapon selection is disabled for the ped, optionally for a particular weapon entry.

```lua
IsWeaponSelectionDisabled(ped: Ped, weaponKey: Hash): boolean
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `weaponKey` (Hash): Optional weapon lookup key. Zero selects the general selection check.

## Returns

True if the requested selection is blocked.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsWeaponSelectionDisabled(PlayerPedId(), 'weaponspec_pistol_service_default'))
```

See also: EnableWeaponSelection
