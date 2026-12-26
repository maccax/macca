---
name: ReleaseAllAudioHandles
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# ReleaseAllAudioHandles

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Stops and releases all handles in the affected audio pool. Copies held by callers become stale.

```lua
ReleaseAllAudioHandles(option: boolean): void
```

## Parameters

- `option` (boolean): Shared stop option for each handle.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ReleaseAllAudioHandles(option)
```
