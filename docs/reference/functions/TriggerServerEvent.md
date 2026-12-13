---
name: TriggerServerEvent
kind: function
category: NETWORK
status: stable
confidence: verified
---

# TriggerServerEvent

Sends an event and its data to the server.

```lua
TriggerServerEvent(eventName: string, ...: any): void
```

## Parameters

- `eventName` (string): Event name agreed between the sender and receiver.
- `...` (any): Additional arguments in call order.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
TriggerServerEvent("example:ready", true)
```

See also: GetNetworkTime
