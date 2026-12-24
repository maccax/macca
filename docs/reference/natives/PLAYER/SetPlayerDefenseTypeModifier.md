---
name: SetPlayerDefenseTypeModifier
kind: native
category: PLAYER
status: stable
confidence: verified
---

# SetPlayerDefenseTypeModifier

Sets the player's defense modifier for a damage category.

```lua
SetPlayerDefenseTypeModifier(player: uint32, defenseType: integer = 10, multiplier: number): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `defenseType` (integer): Identifier of the defense category to modify. Observed values include 10.
- `multiplier` (number): Scaling factor for the quantity named by this function. 1 represents unit scale. Observed values include 0, 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the player takes half of the damage of this category
SetPlayerDefenseTypeModifier(PlayerId(), 10, 0.5)
```

See also: GetPlayerIndex
