---
name: SetCurrentDefenseAgainstPlayersModifier
kind: native
category: PED
status: experimental
confidence: probable
---

# SetCurrentDefenseAgainstPlayersModifier

Adjusts the ped’s current defense against players.

```lua
SetCurrentDefenseAgainstPlayersModifier(ped: Ped, multiplier: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `multiplier` (number): Scaling factor for the quantity named by this function. 1 represents unit scale.

## Returns

No return value.

## Notes

Experimental.

See also: SetAiPlayerDefenseModifierAgainstAi
