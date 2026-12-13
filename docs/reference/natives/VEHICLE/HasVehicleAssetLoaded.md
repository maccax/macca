---
name: HasVehicleAssetLoaded
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# HasVehicleAssetLoaded

Checks whether the requested vehicle asset is loaded.

```lua
HasVehicleAssetLoaded(modelId: int64): boolean
```

## Parameters

- `modelId` (int64): 64-bit model identity. For an existing vehicle use GetEntityModel(vehicle). Preserve the returned value.

## Returns

true if the requested vehicle asset is loaded, otherwise false.

## Notes

Client only. Requires the owning script VM and access to VM calls. Look up the request from its owning script. A missing request gives false.
