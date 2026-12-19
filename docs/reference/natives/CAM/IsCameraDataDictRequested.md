---
name: IsCameraDataDictRequested
kind: native
category: CAM
status: stable
confidence: strong
---

# IsCameraDataDictRequested

Tests whether a camera-data dictionary key occurs in the current registry.

```lua
IsCameraDataDictRequested(dictionaryKey: Hash): boolean
```

## Parameters

- `dictionaryKey` (Hash): Key of the camera data dictionary to look up.

## Returns

The outcome of the test described here.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsCameraDataDictRequested(dictionaryKey))
```

See also: IsCamDataDictLoaded, LoadCameraDataDict
