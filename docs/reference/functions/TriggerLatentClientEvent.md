---
name: TriggerLatentClientEvent
kind: function
category: NETWORK
status: stable
confidence: verified
---

# TriggerLatentClientEvent

Sends a client event using ordinary delivery. The bandwidth argument is accepted for compatibility.

```lua
TriggerLatentClientEvent(eventName: string, targetId: integer, bytesPerSecond: integer, ...: any): void
```

## Parameters

- `eventName` (string): Event name agreed between the sender and receiver.
- `targetId` (integer): Target player’s server ID, or −1 to broadcast.
- `bytesPerSecond` (integer): Requested bandwidth in bytes per second. This version ignores the limit.
- `...` (any): Additional arguments in call order.

## Returns

No return value.

## Notes

Server only.

## Example

```lua
TriggerLatentClientEvent("example:ready", -1, 32000, true)
```

See also: GetNetworkTime
