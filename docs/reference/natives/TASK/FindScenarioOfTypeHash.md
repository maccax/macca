---
name: FindScenarioOfTypeHash
kind: native
category: TASK
status: stable
confidence: strong
---

# FindScenarioOfTypeHash

Finds a nearby scenario point of the requested type.

```lua
FindScenarioOfTypeHash(position: vector3, scenarioHash: Hash, radius: number, searchOption: boolean = false, optionA: boolean = false): Entity
```

## Parameters

- `position` (vector3): World position in x, y, z order.
- `scenarioHash` (Hash): 32-bit identifier of a scenario type.
- `radius` (number): Radius of the relevant area in world distance units.
- `searchOption` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

Scenario-point reference.

## Notes

Client only. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(FindScenarioOfTypeHash(GetEntityCoords(PlayerPedId()), 'DPS_Lean_Wall_OnLeft', 10.0, true, true))
```
