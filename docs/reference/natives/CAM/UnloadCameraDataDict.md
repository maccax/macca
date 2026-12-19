---
name: UnloadCameraDataDict
kind: native
category: CAM
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UnloadCameraDataDict(dictHash)
```

See also: IsCamDataDictLoaded, LoadCameraDataDict
