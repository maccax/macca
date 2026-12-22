---
name: GetPlayerRoutingBucket
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerRoutingBucket

Gives the instance a player is in.

```lua
GetPlayerRoutingBucket(playerId: integer|string): integer
```

## Parameters

- `playerId` (integer or string): ID of the player on the server.

## Returns

The instance, 0 for a player who is not connected.

## Notes

Server only. It already gives the new one right after SetPlayerRoutingBucket.

## Example

```lua
print(GetPlayerRoutingBucket(source))
```

See also: SetPlayerRoutingBucket
