---
name: EnableWeaponSelection
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# EnableWeaponSelection

Enables or disables weapon selection for a ped.

```lua
EnableWeaponSelection(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `enabled` (boolean): True enables the named setting and false clears it.

## Returns

No return value.

## Notes

Client only.

See also: IsWeaponSelectionDisabled
