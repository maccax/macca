---
name: ReleaseAudioHandle
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# ReleaseAudioHandle

Releases the resolved resource and clears both words of the handle in the caller's storage. A second flag controls the release operation.

```lua
ReleaseAudioHandle(handle: bytes[16], option: boolean): bytes[16]
```

## Parameters

- `handle` (bytes[16]): Writable sixteen-byte audio handle cleared on release.
- `option` (boolean): Release option, true in observed uses, effect on playback unconfirmed.

## Returns

- `handle` (bytes[16]): handle

## Notes

Experimental client call.
