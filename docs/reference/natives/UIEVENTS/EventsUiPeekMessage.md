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
EventsUiPeekMessage(channel: Hash, messageOut: output buffer[24]): boolean
```

## Parameters

- `channel` (Hash): Identifier of the interface message channel.
- `messageOut` (output buffer[24]): Receives 24 bytes. The first four bytes hold the message code.

## Returns

True if a message is available.

See also: EventsUiIsPending, EventsUiPopMessage
