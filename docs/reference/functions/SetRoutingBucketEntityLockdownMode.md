---
name: SetRoutingBucketEntityLockdownMode
kind: function
category: NETWORK
status: stable
confidence: verified
---

# SetRoutingBucketEntityLockdownMode

Opens or closes, in one instance, the creation of shared entities by the scripts of the players.

```lua
SetRoutingBucketEntityLockdownMode(bucket: integer, mode: string): void
```

## Parameters

- `bucket` (integer): An instance, 0 by default.
- `mode` (string): 'inactive': the scripts of the players can create shared entities. 'relaxed' or 'strict': only the server can.

## Notes

Server only. It takes over sv_entityLockdown for that instance. The game's own traffic, the players' cars and what they hold never depend on it. relaxed and strict do the same thing here.

## Example

```lua
-- In a race, only the server puts cars on the track.
SetRoutingBucketEntityLockdownMode(12, 'strict')
```

See also: SetPlayerRoutingBucket, SetEntityOrphanMode
