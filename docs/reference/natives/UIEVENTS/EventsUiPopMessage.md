---
name: EventsUiPopMessage
kind: native
category: UIEVENTS
status: stable
confidence: verified
---

# EventsUiPopMessage

Discards the front message from the channel.

```lua
EventsUiPopMessage(channel: Hash): void
```

## Parameters

- `channel` (Hash): Identifier of the interface message channel.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
EventsUiPopMessage(channel)
```

See also: EventsUiIsPending, EventsUiPeekMessage
