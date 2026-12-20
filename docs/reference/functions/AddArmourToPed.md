---
name: AddArmourToPed
kind: function
category: PED
status: stable
confidence: strong
---

# AddArmourToPed

Adds armour to a ped.

```lua
AddArmourToPed(ped: Ped, amount: integer): void
```

## Parameters

- `ped` (Ped): The ped.
- `amount` (integer): Points to add.

## Returns

No return value.

## Notes

Client only. In the game the armour belongs to the vest: a ped that wears none keeps 0. Not tried with a vest yet. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
AddArmourToPed(PlayerPedId(), 25)
```

See also: SetPedArmour
