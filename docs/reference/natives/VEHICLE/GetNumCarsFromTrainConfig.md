---
name: GetNumCarsFromTrainConfig
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetNumCarsFromTrainConfig

Returns the carriage count specified by a train configuration.

```lua
GetNumCarsFromTrainConfig(configHash: Hash): uint32
```

## Parameters

- `configHash` (Hash): 32-bit configuration identifier.

## Returns

The carriage count specified by a train configuration.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetNumCarsFromTrainConfig(configHash))
```
