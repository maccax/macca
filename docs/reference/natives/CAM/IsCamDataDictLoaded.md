---
name: IsCamDataDictLoaded
kind: native
category: CAM
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsCamDataDictLoaded(dictHash))
```

See also: UnloadCameraDataDict, LoadCameraDataDict
