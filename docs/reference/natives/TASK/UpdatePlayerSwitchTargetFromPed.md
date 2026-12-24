---
name: UpdatePlayerSwitchTargetFromPed
kind: native
category: TASK
status: experimental
confidence: strong
---

# UpdatePlayerSwitchTargetFromPed

Tries to update a player switch destination from the character's position and orientation.

```lua
UpdatePlayerSwitchTargetFromPed(ped: Ped): void
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
UpdatePlayerSwitchTargetFromPed(PlayerPedId())
```
