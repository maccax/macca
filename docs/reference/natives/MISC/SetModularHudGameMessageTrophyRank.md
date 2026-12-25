---
name: SetModularHudGameMessageTrophyRank
kind: native
category: MISC
status: experimental
confidence: verified
---

# SetModularHudGameMessageTrophyRank

Sets the trophy rank for the game message banner on the modular HUD.

```lua
SetModularHudGameMessageTrophyRank(rank: integer): void
```

## Parameters

- `rank` (integer): Message trophy rank, initially 2.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- rank: message trophy rank, initially 2
SetModularHudGameMessageTrophyRank(rank)
```
