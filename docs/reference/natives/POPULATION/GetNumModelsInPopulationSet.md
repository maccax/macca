---
name: GetNumModelsInPopulationSet
kind: native
category: POPULATION
status: stable
confidence: verified
---

# GetNumModelsInPopulationSet

Counts the models in a population set. Returns zero when the set is unavailable.

```lua
GetNumModelsInPopulationSet(populationSet: Hash): uint32
```

## Parameters

- `populationSet` (Hash): Population set name or hash. Select a set containing the desired model type. Examples: 0xCCE2BF16, 527504153, 0xFC15F048, 0xC7C5AB45.

## Returns

Model count, from 0 through 65535.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetNumModelsInPopulationSet(populationSet))
```

See also: GetPedModelNameInPopulationSet
