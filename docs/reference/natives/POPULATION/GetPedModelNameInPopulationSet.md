---
name: GetPedModelNameInPopulationSet
kind: native
category: POPULATION
status: experimental
confidence: probable
---

# GetPedModelNameInPopulationSet

Looks up a ped model in a population set by index. A missing set yields zero. The result is an opaque 64-bit model value.

```lua
GetPedModelNameInPopulationSet(populationSet: Hash, modelIndex: integer): int64
```

## Parameters

- `populationSet` (Hash): Population set name or hash. Select a set containing the desired model type. Examples: 527504153, 0xFC15F048, 0xC7C5AB45.
- `modelIndex` (integer): Zero-based index strictly below GetNumModelsInPopulationSet for this set.

## Returns

Opaque 64-bit model value, or zero for a missing set.

See also: GetNumModelsInPopulationSet
