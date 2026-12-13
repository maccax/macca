---
name: GetTrainModelFromTrainConfigByCarIndex
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# GetTrainModelFromTrainConfigByCarIndex

Returns the model identifier at a position in the train configuration.

```lua
GetTrainModelFromTrainConfigByCarIndex(configHash: Hash, carriageIndex: integer): int64
```

## Parameters

- `configHash` (Hash): 32-bit configuration identifier.
- `carriageIndex` (integer): Index of the car within the train or configuration.

## Returns

The model identifier at a position in the train configuration.

## Notes

Client only.
