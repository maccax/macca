---
name: SetPedDefenseTypeModifier
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedDefenseTypeModifier

Sets a ped's defense multiplier for a damage category.

```lua
SetPedDefenseTypeModifier(ped: Ped, defenseType: integer, multiplier: number): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `defenseType` (integer): Defense type from 0 through 18.
- `multiplier` (number): Multiplier to apply. Use 1 for neutral.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedDefenseTypeModifier(PlayerPedId(), 0, 1.0)
```
