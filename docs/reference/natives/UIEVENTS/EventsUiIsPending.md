---
name: EventsUiIsPending
kind: native
category: UIEVENTS
status: stable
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

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(EventsUiIsPending(channel))
```

See also: EventsUiPeekMessage, EventsUiPopMessage
