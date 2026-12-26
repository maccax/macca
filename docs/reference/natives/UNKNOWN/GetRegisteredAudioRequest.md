---
name: GetRegisteredAudioRequest
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# GetRegisteredAudioRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Retrieves a registered audio request as a managed reference. Check that it is still valid.

```lua
GetRegisteredAudioRequest(requestKey: Hash): int64
```

## Parameters

- `requestKey` (Hash): Audio request key.

## Returns

Retrieves a registered audio request as a managed reference. Check that it is still valid.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- requestKey: audio request key
print(GetRegisteredAudioRequest(requestKey))
```
