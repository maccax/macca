---
name: ModifyPlayerUiPromptForPed
kind: native
category: PLAYER
status: stable
confidence: strong
---

# ModifyPlayerUiPromptForPed

Changes a player interaction prompt associated with a ped.

```lua
ModifyPlayerUiPromptForPed(player: uint32, ped: Ped, promptType: integer, promptMode: integer, enabled: boolean): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `promptType` (integer): Category of interaction prompt.
- `promptMode` (integer): Mode of the interaction prompt.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ModifyPlayerUiPromptForPed(PlayerId(), PlayerPedId(), 0, 0, true)
```

See also: ModifyPlayerUiPrompt
