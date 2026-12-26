---
name: UpdatePlayerSwitchTargetFromPed
kind: native
category: TASK
status: experimental
confidence: strong
---

# UpdatePlayerSwitchTargetFromPed

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tries to change where a change of character leads, from the position and the orientation of a character.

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
