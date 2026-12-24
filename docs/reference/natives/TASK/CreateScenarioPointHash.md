---
name: CreateScenarioPointHash
kind: native
category: TASK
status: stable
confidence: strong
---

# CreateScenarioPointHash

Creates a scenario point of the requested type at a world position.

```lua
CreateScenarioPointHash(requestedPoint: ScenarioPoint, scenarioHash: Hash, position: vector3, heading: number, range: number, optionA: boolean = false): ScenarioPoint
```

## Parameters

- `requestedPoint` (ScenarioPoint): Optional point identity. Pass 0 to request a new point. An already registered identity is rejected.
- `scenarioHash` (Hash): 32-bit identifier of a scenario type. Observed values include 0xA98783F1, 604595446, 878747052.
- `position` (vector3): World position in x, y, z order.
- `heading` (number): Target heading in the game's angular convention, in degrees.
- `range` (number): Range setting for this task. Special negative values may be task-specific. Observed values include -1, 0.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

The new scenario-point reference.

## Notes

Client only. Requires the owning script VM and access to VM calls. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation. Pass 0 for a new point identity. The result belongs to the creating script. A failed creation returns an empty reference. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians. A scenario the game does not have is told once in the F8 console, with the line of the script.

## Example

```lua
print(CreateScenarioPointHash(requestedPoint, scenarioHash, GetEntityCoords(PlayerPedId()), 1.0, 1.0, true))
```
