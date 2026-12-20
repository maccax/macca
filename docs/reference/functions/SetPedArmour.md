---
name: SetPedArmour
kind: function
category: PED
status: stable
confidence: strong
---

# SetPedArmour

Fills the armour of a ped.

```lua
SetPedArmour(ped: Ped, amount: integer): void
```

## Parameters

- `ped` (Ped): The ped.
- `amount` (integer): From 0 to 100.

## Returns

No return value.

## Notes

Client only. In the game the armour belongs to the vest: a ped that wears none keeps 0. Not tried with a vest yet. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
SetPedArmour(PlayerPedId(), 100)
```

See also: GetPedArmour, AddArmourToPed
