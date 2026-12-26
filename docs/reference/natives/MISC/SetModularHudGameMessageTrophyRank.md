---
name: SetModularHudGameMessageTrophyRank
kind: native
category: MISC
status: experimental
confidence: verified
---

# SetModularHudGameMessageTrophyRank

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
