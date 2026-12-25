---
name: UnregisterEntityAudioListener
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# UnregisterEntityAudioListener

Removes a registered entity audio listener by identifier.

```lua
UnregisterEntityAudioListener(listenerId: integer): void
```

## Parameters

- `listenerId` (integer): Identifier returned by registration.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- listenerId: identifier returned by registration
UnregisterEntityAudioListener(listenerId)
```
