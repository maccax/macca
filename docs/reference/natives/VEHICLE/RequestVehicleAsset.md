---
name: RequestVehicleAsset
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# RequestVehicleAsset

Requests loading of a vehicle asset.

```lua
RequestVehicleAsset(modelId: Model, requestFlags: uint32): void
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).
- `requestFlags` (uint32): Option bits for this operation. The effect of each bit is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Requires the owning script VM and access to VM calls. The model ID and request flags must both be nonzero for a request to be registered. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestVehicleAsset(0, 0)
```
