---
name: SetAiPlayerDefenseModifierAgainstAi
kind: native
category: PLAYER
status: stable
confidence: strong
---

# SetAiPlayerDefenseModifierAgainstAi

Adjusts player defense against AI.

```lua
SetAiPlayerDefenseModifierAgainstAi(player: uint32, multiplier: number): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `multiplier` (number): Scaling factor for the quantity named by this function. 1 represents unit scale.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAiPlayerDefenseModifierAgainstAi(PlayerId(), 1.0)
```

See also: SetCurrentDefenseAgainstPlayersModifier
