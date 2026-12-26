---
name: QueuePlayerFlag
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# QueuePlayerFlag

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Queues a player flag with preset removal conditions.

```lua
QueuePlayerFlag(key: Hash): void
```

## Parameters

- `key` (Hash): Flag key to set.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- key: flag key to set
QueuePlayerFlag(key)
```
