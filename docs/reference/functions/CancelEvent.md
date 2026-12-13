---
name: CancelEvent
kind: function
category: EVENT
status: stable
confidence: verified
---

# CancelEvent

Marks the current event as cancelled.

```lua
CancelEvent(): void
```

## Returns

No return value.

## Notes

Client and server.

## Example

```lua
AddEventHandler("example:deny", function() CancelEvent() end)
```

See also: WasEventCanceled
