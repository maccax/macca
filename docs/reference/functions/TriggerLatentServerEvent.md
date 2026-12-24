---
name: TriggerLatentServerEvent
kind: function
category: NETWORK
status: stable
confidence: verified
---

# TriggerLatentServerEvent

Sends a big load to the server without holding back the other events: it leaves in pieces, and the event fires on the server once everything has arrived.

```lua
TriggerLatentServerEvent(eventName: string, bytesPerSecond: number, ...: any): void
```

## Parameters

- `eventName` (string): Event name agreed between the sender and receiver.
- `bytesPerSecond` (number): How fast it leaves, in bytes per second. 0 : as fast as the link allows, half of the player's budget (network_playerBytesPerSecond), which it never exceeds.
- `...` (any): The arguments of the event, up to 2 MiB in all.

## Returns

No return value.

## Notes

Client only. The server registers it like any event, with RegisterNetEvent, and source is the player. Check what you receive: a player can send anything. Under 4 KiB, or to a server older than 0.6.2, it is sent as an ordinary event.

## Example

```lua
-- client: a heavy message, that lets everything else through
local drawing = {}
for i = 1, 20000 do drawing[i] = i % 256 end
TriggerLatentServerEvent('tablet:drawing', 0, drawing)
```

See also: TriggerServerEvent
