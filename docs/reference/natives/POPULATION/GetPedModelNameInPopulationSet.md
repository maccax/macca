---
name: GetPedModelNameInPopulationSet
kind: native
category: POPULATION
status: stable
confidence: verified
---

# GetPedModelNameInPopulationSet

Looks up a ped model in a population set by index. A missing set yields zero. The result is an opaque 64-bit model value.

```lua
GetPedModelNameInPopulationSet(populationSet: Hash, modelIndex: integer): Model
```

## Parameters

- `populationSet` (Hash): Population set name or hash. Select a set containing the desired model type. Examples include 527504153, 0xFC15F048, 0xC7C5AB45.
- `modelIndex` (integer): Zero-based index strictly below GetNumModelsInPopulationSet for this set.

## Returns

The hash of the model at that index, like GetHashKey, or 0 for a missing set.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedModelNameInPopulationSet(populationSet, 0))
```

See also: GetNumModelsInPopulationSet
