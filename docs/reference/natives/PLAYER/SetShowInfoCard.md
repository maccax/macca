---
name: SetShowInfoCard
kind: native
category: PLAYER
status: stable
confidence: strong
---

# SetShowInfoCard

Sets whether the player's information card is shown.

```lua
SetShowInfoCard(player: uint32, enabled: boolean): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include false, true.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetShowInfoCard(PlayerId(), true)
```

See also: GetPlayerIndex
