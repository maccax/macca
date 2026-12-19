---
name: GetGroupSize
kind: native
category: PED
status: experimental
confidence: verified
---

# GetGroupSize

Writes leader presence and follower count for a group.

```lua
GetGroupSize(group: Entity): (integer, integer)
```

## Parameters

- `group` (Entity): Script group handle from CreateGroup or GetPedGroupIndex.

## Returns

- `hasLeader` (integer): 1 if the group has a leader, otherwise 0.
- `followerCount` (integer): Number of members excluding the leader.

## Notes

Client only.
