---
name: LoadCameraDataDict
kind: native
category: CAM
status: experimental
confidence: strong
---

# LoadCameraDataDict

Requests a camera data dictionary for later use.

```lua
LoadCameraDataDict(dictHash: Hash): void
```

## Parameters

- `dictHash` (Hash): 32-bit name hash of the camera data dictionary. Use the same identifier for load, test and release.

## Returns

No return value.

## Notes

Client only.

See also: IsCamDataDictLoaded, UnloadCameraDataDict
