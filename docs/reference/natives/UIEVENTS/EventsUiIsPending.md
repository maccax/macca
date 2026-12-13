---
name: EventsUiIsPending
kind: native
category: UIEVENTS
status: experimental
confidence: verified
---

# EventsUiIsPending

Checks whether the channel has a message waiting.

```lua
EventsUiIsPending(channel: Hash): boolean
```

## Parameters

- `channel` (Hash): Identifier of the interface message channel.

## Returns

True if a message is available.

See also: EventsUiPeekMessage, EventsUiPopMessage
