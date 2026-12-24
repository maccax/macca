---
name: CreateScenarioPointHashAttachedToEntity
kind: native
category: TASK
status: stable
confidence: strong
---

# CreateScenarioPointHashAttachedToEntity

Creates a scenario point attached to an entity.

```lua
CreateScenarioPointHashAttachedToEntity(parentEntity: Entity, requestedPoint: ScenarioPoint, scenarioHash: Hash, offset: vector3, heading: number, range: number, optionA: boolean = false): ScenarioPoint
```

## Parameters

- `parentEntity` (Entity): Entity to which the point is attached.
- `requestedPoint` (ScenarioPoint): Optional point identity. Pass 0 to request a new point. An already registered identity is rejected.
- `scenarioHash` (Hash): 32-bit identifier of a scenario type. Observed values include 681208293.
- `offset` (vector3): Offset relative to the reference entity along its axes.
- `heading` (number): Target heading in the game's angular convention, in degrees.
- `range` (number): Range setting for this task. Special negative values may be task-specific. Observed values include 0.
- `optionA` (boolean): Switch for this operation. Its precise behavioural effect is unconfirmed. Accepts true or false.

## Returns

The new scenario-point reference.

## Notes

Client only. Requires the owning script VM and access to VM calls. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation. Pass the parent entity first and 0 for a new point identity. A successful creation returns a script-owned point. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- a place to use one metre in front of an object (0: a new one)
local function placeAt(object, scenario)
    return CreateScenarioPointHashAttachedToEntity(object, 0, scenario, vector3(0.0, 1.0, 0.0), 180.0, 5.0)
end
```
