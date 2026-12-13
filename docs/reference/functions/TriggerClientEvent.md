---
name: TriggerClientEvent
kind: function
category: NETWORK
status: stable
confidence: verified
---

# TriggerClientEvent

Sends an event to one client or broadcasts to all clients.

```lua
TriggerClientEvent(eventName: string, targetId: integer, ...: any): void
```

## Parameters

- `eventName` (string): Event name agreed between the sender and receiver.
- `targetId` (integer): Target player’s server ID, or −1 to broadcast.
- `...` (any): Additional arguments in call order.

## Returns

No return value.

## Notes

Server only.

## Example

```lua
TriggerClientEvent("example:ready", -1, true)
```

See also: GetNetworkTime
