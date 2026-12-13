---
name: DropPlayer
kind: function
category: PLAYER
status: stable
confidence: verified
---

# DropPlayer

Disconnects the specified player and supplies the reason.

```lua
DropPlayer(serverId: PlayerId, reason: string?): void
```

## Parameters

- `serverId` (PlayerId): ID of the player on the server. Server-side lookups also accept a decimal string.
- `reason` (string?): Disconnection message. Omit for the server's default message.

## Returns

No return value.

## Notes

Server only.

## Example

```lua
local function disconnect(id, reason)
    if DoesPlayerExist(id) then DropPlayer(id, reason) end
end
```

See also: GetPlayerName
