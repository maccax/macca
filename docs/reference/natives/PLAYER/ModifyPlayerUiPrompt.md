---
name: ModifyPlayerUiPrompt
kind: native
category: PLAYER
status: stable
confidence: strong
---

# ModifyPlayerUiPrompt

Changes a player interaction prompt.

```lua
ModifyPlayerUiPrompt(player: uint32, promptType: integer, promptMode: integer, disabled: boolean): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `promptType` (integer): Category of interaction prompt.
- `promptMode` (integer): Mode of the interaction prompt.
- `disabled` (boolean): true disables the selected feature. false releases that disable state.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ModifyPlayerUiPrompt(PlayerId(), 0, 0, true)
```

See also: ModifyPlayerUiPromptForPed
