---
name: TriggerEvent
kind: function
category: EVENT
status: stable
confidence: verified
---

# TriggerEvent

Dispatches an event on the current side with the supplied arguments.

```lua
TriggerEvent(eventName: string, ...: any): void
```

## Parameters

- `eventName` (string): Event name agreed between the sender and receiver.
- `...` (any): Additional arguments in call order.

## Returns

No return value.

## Notes

Client and server.

## Example

```lua
TriggerEvent("example:ready", 1)
```

See also: AddEventHandler, RemoveEventHandler
