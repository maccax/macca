---
name: IsCamDataDictLoaded
kind: native
category: CAM
status: experimental
confidence: strong
---

# IsCamDataDictLoaded

Checks whether a camera data dictionary has finished loading.

```lua
IsCamDataDictLoaded(dictHash: Hash): boolean
```

## Parameters

- `dictHash` (Hash): 32-bit name hash of the camera data dictionary. Use the same identifier for load, test and release.

## Returns

True if a camera data dictionary has finished loading.

## Notes

Client only.

See also: UnloadCameraDataDict, LoadCameraDataDict
