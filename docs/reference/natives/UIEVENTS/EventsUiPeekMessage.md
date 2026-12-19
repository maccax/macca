---
name: EventsUiPeekMessage
kind: native
category: UIEVENTS
status: experimental
confidence: verified
---

# EventsUiPeekMessage

Copies the front message and leaves it in the queue.

```lua
EventsUiPeekMessage(channel: Hash): (boolean, bytes[24])
```

## Parameters

- `channel` (Hash): Identifier of the interface message channel.

## Returns

- `found` (boolean): True if a message is available.
- `messageOut` (bytes[24]): First 24-byte message, left in the queue.

See also: EventsUiIsPending, EventsUiPopMessage
