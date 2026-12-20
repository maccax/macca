---
name: SetPedCanSwitchWeapon
kind: function
category: WEAPON
status: stable
confidence: strong
---

# SetPedCanSwitchWeapon

Allows a ped to change weapon, or not.

```lua
SetPedCanSwitchWeapon(ped: Ped, can: boolean): void
```

## Parameters

- `ped` (Ped): The ped.
- `can` (boolean): true: allowed.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
SetPedCanSwitchWeapon(PlayerPedId(), false)
```

See also: EnableWeaponSelection
