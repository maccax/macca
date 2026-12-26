---
name: UnregisterEntityAudioListener
kind: native
category: UNKNOWN
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UnregisterEntityAudioListener(0)
```
