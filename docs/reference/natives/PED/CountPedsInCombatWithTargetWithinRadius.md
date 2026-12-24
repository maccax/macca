---
name: CountPedsInCombatWithTargetWithinRadius
kind: native
category: PED
status: stable
confidence: verified
---

# CountPedsInCombatWithTargetWithinRadius

Counts attackers targeting the ped within a sphere centred at the supplied coordinates.

```lua
CountPedsInCombatWithTargetWithinRadius(ped: Ped, position: vector3, radius: number, combatFlags: integer): integer
```

## Parameters

- `ped` (Ped): Target of the combatants being counted. The search centre is supplied separately.
- `position` (vector3): World coordinates of the point, in world distance units.
- `radius` (number): Radius measured from the supplied centre, in world distance units. Observed values include 20, 80, 50.
- `combatFlags` (integer): Bit mask used to filter the combatants counted. Individual bit meanings remain unconfirmed. Observed values include 0, 1, 620756992.

## Returns

Number of matching attackers in the sphere.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CountPedsInCombatWithTargetWithinRadius(PlayerPedId(), GetEntityCoords(PlayerPedId()), 20.0, 0))
```

See also: CountPedsInCombatWithTarget
