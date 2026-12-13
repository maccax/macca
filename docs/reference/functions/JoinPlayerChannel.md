---
name: JoinPlayerChannel
kind: function
category: NETWORK
status: stable
confidence: verified
---

# JoinPlayerChannel

Subscribes a connected player to a named channel.

```lua
JoinPlayerChannel(serverId: PlayerId, channel: string): boolean
```

## Parameters

- `serverId` (PlayerId): ID of the player on the server. Server-side lookups also accept a decimal string.
- `channel` (string): Nonempty channel name of at most 64 bytes.

## Returns

true if membership changed. An absent player raises an error.

## Notes

Server only.

## Example

```lua
local id = GetPlayerFromIndex(0)
if id then print(JoinPlayerChannel(id, "crew")) end
```

See also: LeavePlayerChannel, TriggerClientEventInChannel
