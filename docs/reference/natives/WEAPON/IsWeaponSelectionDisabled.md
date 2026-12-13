---
name: IsWeaponSelectionDisabled
kind: native
category: WEAPON
status: experimental
confidence: probable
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

See also: EnableWeaponSelection
