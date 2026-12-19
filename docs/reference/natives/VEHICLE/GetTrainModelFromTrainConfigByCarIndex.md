---
name: GetTrainModelFromTrainConfigByCarIndex
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetTrainModelFromTrainConfigByCarIndex

Returns the model identifier at a position in the train configuration.

```lua
GetTrainModelFromTrainConfigByCarIndex(configHash: Hash, carriageIndex: integer): Model
```

## Parameters

- `configHash` (Hash): 32-bit configuration identifier.
- `carriageIndex` (integer): Index of the car within the train or configuration.

## Returns

The hash of the model at that position in the train, like GetHashKey.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetTrainModelFromTrainConfigByCarIndex(configHash, 0))
```
