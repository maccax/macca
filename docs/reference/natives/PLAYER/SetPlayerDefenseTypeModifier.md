---
name: SetPlayerDefenseTypeModifier
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# SetPlayerDefenseTypeModifier

Sets the player’s defense modifier for a damage category.

```lua
SetPlayerDefenseTypeModifier(player: uint32, defenseType: integer, multiplier: number): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `defenseType` (integer): Identifier of the defense category to modify. Observed values include 10.
- `multiplier` (number): Scaling factor for the quantity named by this function. 1 represents unit scale. Observed values include 0, 1.

## Returns

No return value.

## Notes

Experimental.

See also: GetPlayerIndex
