---
name: QueueWorldEventRequestFromDescriptor
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# QueueWorldEventRequestFromDescriptor

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Queues an event request when the definition exists and at least one of the first two parameters is nonzero. True means the request was queued.

```lua
QueueWorldEventRequestFromDescriptor(eventInput: bytes[40]): boolean
```

## Parameters

- `eventInput` (bytes[40]): Mode first, sixteen-byte reference at offset 4, key at 20, parameters at 24, 28 and 32, then four one-byte options.

## Returns

Queues an event request when the definition exists and at least one of the first two parameters is nonzero. True means the request was queued.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
QueueWorldEventRequestFromDescriptor(eventInput)
```
