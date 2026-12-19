---
name: SetCurrentDefenseAgainstPlayersModifier
kind: native
category: PED
status: stable
confidence: strong
---

# SetCurrentDefenseAgainstPlayersModifier

Scales weapon damage received from players. A value of 0.5 halves it and 2 doubles it. Negative values are treated as zero.

```lua
SetCurrentDefenseAgainstPlayersModifier(ped: Ped, multiplier: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `multiplier` (number): Scaling factor for the quantity named by this function. 1 represents unit scale.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetCurrentDefenseAgainstPlayersModifier(PlayerPedId(), 1.0)
```

See also: SetAiPlayerDefenseModifierAgainstAi
