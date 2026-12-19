---
name: EventsUiPeekMessage
kind: native
category: UIEVENTS
status: stable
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

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, messageOut = EventsUiPeekMessage(channel)
print(found, messageOut)
```

See also: EventsUiIsPending, EventsUiPopMessage
