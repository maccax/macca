---
name: TriggerLatentClientEvent
kind: function
category: NETWORK
status: stable
confidence: verified
---

# TriggerLatentClientEvent

Sends a big load to a player without holding back the other events: it leaves in pieces, and the event fires on the client once everything has arrived.

```lua
TriggerLatentClientEvent(eventName: string, targetId: integer, bytesPerSecond: number, ...: any): void
```

## Parameters

- `eventName` (string): Event name agreed between the sender and receiver.
- `targetId` (integer): Target player's server ID, or -1 to broadcast.
- `bytesPerSecond` (number): How fast it leaves, in bytes per second. 0 : as fast as the link allows, half of the player's budget (network_playerBytesPerSecond), which it never exceeds.
- `...` (any): The arguments of the event, up to 8 MiB in all.

## Returns

No return value.

## Notes

Server only. The client registers it like any event, with RegisterNetEvent. It may arrive after events sent later. Under 4 KiB, or to a player whose Macca is older than 0.6.1, it is sent as an ordinary event.

## Example

```lua
local rows = json.decode(LoadResourceFile(GetCurrentResourceName(), "houses.json")) TriggerLatentClientEvent("houses:list", source, 32000, rows)
```

See also: TriggerClientEvent
