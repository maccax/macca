---
name: SetPlayerRoutingBucket
kind: function
category: PLAYER
status: stable
confidence: verified
---

# SetPlayerRoutingBucket

Moves a player to an instance: they see and hear only the players and the entities of the same one.

```lua
SetPlayerRoutingBucket(playerId: integer|string, bucket: integer): void
```

## Parameters

- `playerId` (integer or string): ID of the player on the server.
- `bucket` (integer): The instance, 0 to 4294967295. Everyone starts in 0.

## Returns

No return value. An error for a player who is not connected.

## Notes

Server only. Their character, the vehicle they drive and the passers-by they simulate come along. The entities and the objects that their scripts created for every player stay in the instance they were in. The objects and vehicles of the server scripts are in instance 0.

## Example

```lua
RegisterNetEvent('house:enter', function(house) SetPlayerRoutingBucket(source, 1000 + house) end)
```

See also: GetPlayerRoutingBucket, SetRoutingBucketEntityLockdownMode
