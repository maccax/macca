---
name: GetNumModelsInPopulationSet
kind: native
category: POPULATION
status: stable
confidence: verified
---

# GetNumModelsInPopulationSet

Says how many models a group of people has. The game puts such a group in each place: a crowd, a gang, the staff of a hotel.

```lua
GetNumModelsInPopulationSet(populationSet: Hash): uint32
```

## Parameters

- `populationSet` (Hash): A group of people who go together, by its name or its hash, for example 0xA06EFE5F, the crowd of the Mud Club.

## Returns

How many models it has, or 0 when the game has no such group.

## Notes

Client only. Tried in the game on 24/12/2026: the game has 3,557 groups of people and animals, with 6,599 models. The groups of vehicles are not in it.

## Example

```lua
-- everyone the game puts at the Mud Club
local crowd = 0xA06EFE5F
for i = 0, GetNumModelsInPopulationSet(crowd) - 1 do
    print(GetPedModelNameInPopulationSet(crowd, i))
end
```

See also: GetPedModelNameInPopulationSet
