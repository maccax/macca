---
name: GetPedModelNameInPopulationSet
kind: native
category: POPULATION
status: stable
confidence: verified
---

# GetPedModelNameInPopulationSet

Gives one of the models of a group of people.

```lua
GetPedModelNameInPopulationSet(populationSet: Hash, modelIndex: integer): Model
```

## Parameters

- `populationSet` (Hash): A group of people who go together, by its name or its hash, for example 0xA06EFE5F, the crowd of the Mud Club.
- `modelIndex` (integer): From 0 to GetNumModelsInPopulationSet minus one.

## Returns

The model, like GetHashKey: ready for CreatePed. 0 when the game has no such group.

## Notes

Client only. Tried in the game on 24/12/2026 on the 3,557 groups of the game.

## Example

```lua
-- someone who looks right in the crowd of the Mud Club
local crowd = 0xA06EFE5F
local model = GetPedModelNameInPopulationSet(crowd, math.random(0, GetNumModelsInPopulationSet(crowd) - 1))
```

See also: GetNumModelsInPopulationSet
