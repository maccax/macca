---
name: SetPedStaminaProfileModifierEnabled
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetPedStaminaProfileModifierEnabled

Enables or removes the ped's profile stamina modifier. A separate option is forwarded.

```lua
SetPedStaminaProfileModifierEnabled(ped: Ped, enabled: boolean, otherSwitch: boolean): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `enabled` (boolean): True to enable, false to disable.
- `otherSwitch` (boolean): Second option independent of the first.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPedStaminaProfileModifierEnabled(ped, enabled, otherSwitch)
```
