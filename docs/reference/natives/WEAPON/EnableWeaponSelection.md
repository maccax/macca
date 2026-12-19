---
name: EnableWeaponSelection
kind: native
category: WEAPON
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
EnableWeaponSelection(PlayerPedId(), true)
```

See also: IsWeaponSelectionDisabled
