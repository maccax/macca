---
name: UnloadCameraDataDict
kind: native
category: CAM
status: experimental
confidence: strong
---

# UnloadCameraDataDict

Releases a camera data dictionary requested by the script.

```lua
UnloadCameraDataDict(dictHash: Hash): void
```

## Parameters

- `dictHash` (Hash): 32-bit name hash of the camera data dictionary. Use the same identifier for load, test and release.

## Returns

No return value.

## Notes

Client only.

See also: IsCamDataDictLoaded, LoadCameraDataDict
