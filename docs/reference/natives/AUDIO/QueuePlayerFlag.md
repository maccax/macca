---
name: QueuePlayerFlag
kind: native
category: AUDIO
status: stable
confidence: strong
---

# QueuePlayerFlag

Queues a player flag with preset removal conditions.

```lua
QueuePlayerFlag(key: Hash): void
```

## Parameters

- `key` (Hash): Flag key to set.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
QueuePlayerFlag(key)
```
