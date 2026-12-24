---
name: ClearPlayerUiPromptOverridesForPed
kind: native
category: PLAYER
status: stable
confidence: verified
---

# ClearPlayerUiPromptOverridesForPed

Clears the player's prompt overrides for one ped.

```lua
ClearPlayerUiPromptOverridesForPed(player: uint32, ped: Ped): void
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.
- `ped` (Ped): Current ped handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPlayerUiPromptOverridesForPed(PlayerId(), PlayerPedId())
```
