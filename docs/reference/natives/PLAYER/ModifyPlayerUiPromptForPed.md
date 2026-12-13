---
name: ModifyPlayerUiPromptForPed
kind: native
category: PLAYER
status: experimental
confidence: probable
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

Experimental.

See also: ModifyPlayerUiPrompt
