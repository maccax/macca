---
name: DoesVehiclePresetMatchModel
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# DoesVehiclePresetMatchModel

Checks that the fixed preset is active and matches the supplied model.

```lua
DoesVehiclePresetMatchModel(modelId: Model, presetHash: Hash): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).
- `presetHash` (Hash): Key of a fixed preset compatible with the model.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesVehiclePresetMatchModel('akane', presetHash))
```
