---
name: DoesPlayerExist
kind: function
category: PLAYER
status: stable
confidence: verified
---

# DoesPlayerExist

Checks whether a server ID belongs to a known player.

```lua
DoesPlayerExist(serverId: PlayerId): boolean
```

## Parameters

- `serverId` (PlayerId): ID of the player on the server. Server-side lookups also accept a decimal string.

## Returns

true for a known player.

## Notes

Server only.

## Example

```lua
print(DoesPlayerExist(1))
```

See also: GetPlayerName
