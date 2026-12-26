---
name: ReleaseAudioHandle
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# ReleaseAudioHandle

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Releases the resolved resource and clears both words of the handle in the caller's storage. A second flag controls the release operation.

```lua
ReleaseAudioHandle(handle: bytes[16], option: boolean): bytes[16]
```

## Parameters

- `handle` (bytes[16]): Writable sixteen-byte audio handle cleared on release.
- `option` (boolean): Release option, true in observed uses, effect on playback not confirmed yet.

## Returns

- `handle` (bytes[16]): Not described yet.

## Notes

Experimental client call.
