---
name: ReleaseAllAudioHandles
kind: native
category: AUDIO
status: stable
confidence: strong
---

# ReleaseAllAudioHandles

Stops and releases all handles in the affected audio pool. Copies held by callers become stale.

```lua
ReleaseAllAudioHandles(option: boolean): void
```

## Parameters

- `option` (boolean): Shared stop option for each handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReleaseAllAudioHandles(true)
```
