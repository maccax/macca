---
name: GetRegisteredAudioRequest
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# GetRegisteredAudioRequest

Retrieves a registered audio request as a managed reference. Check that it is still valid.

```lua
GetRegisteredAudioRequest(requestKey: Hash): int64
```

## Parameters

- `requestKey` (Hash): Audio request key.

## Returns

A managed reference to the registered audio request, subject to a validity check.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetRegisteredAudioRequest(requestKey))
```
