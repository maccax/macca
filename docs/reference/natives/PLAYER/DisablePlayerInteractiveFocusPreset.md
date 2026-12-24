---
name: DisablePlayerInteractiveFocusPreset
kind: native
category: PLAYER
status: stable
confidence: verified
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DisablePlayerInteractiveFocusPreset(PlayerId(), presetHash)
```

See also: GetPlayerIndex
