---
name: SetShowInfoCard
kind: native
category: PLAYER
status: experimental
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

Client only.

See also: GetPlayerIndex
