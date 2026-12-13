---
name: RemoveVehicleAsset
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# RemoveVehicleAsset

Releases a requested vehicle asset.

```lua
RemoveVehicleAsset(modelId: int64): void
```

## Parameters

- `modelId` (int64): 64-bit model identity. For an existing vehicle use GetEntityModel(vehicle). Preserve the returned value.

## Returns

No return value.

## Notes

Client only. Requires the owning script VM and access to VM calls. Release the request in the same script that acquired the vehicle asset.
