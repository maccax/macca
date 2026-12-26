---
name: CanCreateAudioRequest
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# CanCreateAudioRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether an audio request can be created for this key. Returns false if the pool is full.

```lua
CanCreateAudioRequest(requestKey: Hash): boolean
```

## Parameters

- `requestKey` (Hash): Audio request key.

## Returns

Checks whether an audio request can be created for this key. Returns false if the pool is full.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- requestKey: audio request key
print(CanCreateAudioRequest(requestKey))
```
