---
name: TriggerLatentServerEvent
kind: function
category: NETWORK
status: stable
confidence: verified
---

# TriggerLatentServerEvent

Sends a server event using ordinary delivery. The bandwidth argument is accepted for compatibility.

```lua
TriggerLatentServerEvent(eventName: string, bytesPerSecond: integer, ...: any): void
```

## Parameters

- `eventName` (string): Event name agreed between the sender and receiver.
- `bytesPerSecond` (integer): Requested bandwidth in bytes per second. This version ignores the limit.
- `...` (any): Additional arguments in call order.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
TriggerLatentServerEvent("example:ready", 32000, true)
```

See also: GetNetworkTime
