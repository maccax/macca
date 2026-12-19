---
name: CountPedsInCombatWithTarget
kind: native
category: PED
status: stable
confidence: verified
---

# CountPedsInCombatWithTarget

Counts peds fighting the given target under the supplied filter.

```lua
CountPedsInCombatWithTarget(ped: Ped, combatFlags: integer): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `combatFlags` (integer): Bit mask used to filter the combatants counted. Individual bit meanings remain unconfirmed. Observed values include 1, 8, 1049088, 536871424, 536871428, 620757508.

## Returns

Number of matching attackers. A missing target gives 0.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CountPedsInCombatWithTarget(PlayerPedId(), 0))
```

See also: CountPedsInCombatWithTargetWithinRadius
