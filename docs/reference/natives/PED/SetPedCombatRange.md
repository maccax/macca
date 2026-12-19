---
name: SetPedCombatRange
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedCombatRange

Selects the ped's combat range preference.

```lua
SetPedCombatRange(ped: Ped, rangeMode: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `rangeMode` (integer): Preferred combat range category. Observed values include 0, 3.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedCombatRange(PlayerPedId(), 0)
```

See also: GetPedCombatRange
