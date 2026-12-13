---
name: DisablePlayerInteractiveFocusPreset
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# DisablePlayerInteractiveFocusPreset

Disables a player interaction focus preset.

```lua
DisablePlayerInteractiveFocusPreset(player: uint32, presetHash: Hash): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `presetHash` (Hash): Identifier of the preset appropriate to this action.

## Returns

No return value.

## Notes

Experimental.

See also: GetPlayerIndex
