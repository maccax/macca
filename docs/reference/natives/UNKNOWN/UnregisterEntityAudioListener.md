---
name: UnregisterEntityAudioListener
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# UnregisterEntityAudioListener

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
