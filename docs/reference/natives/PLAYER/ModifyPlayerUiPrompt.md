---
name: ModifyPlayerUiPrompt
kind: native
category: PLAYER
status: experimental
confidence: probable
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

Experimental.

See also: ModifyPlayerUiPromptForPed
