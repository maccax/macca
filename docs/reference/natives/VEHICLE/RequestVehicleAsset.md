---
name: RequestVehicleAsset
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# RequestVehicleAsset

Requests loading of a vehicle asset.

```lua
RequestVehicleAsset(modelId: int64, requestFlags: uint32): void
```

## Parameters

- `modelId` (int64): 64-bit model identity. For an existing vehicle use GetEntityModel(vehicle). Preserve the returned value.
- `requestFlags` (uint32): Option bits for this operation. The effect of each bit is unconfirmed.

## Returns

No return value.

## Notes

Client only. Requires the owning script VM and access to VM calls. The model ID and request flags must both be nonzero for a request to be registered.
