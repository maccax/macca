---
name: GetGroupSize
kind: native
category: PED
status: experimental
confidence: guess
---

# GetGroupSize

Writes leader presence and follower count for a group.

```lua
GetGroupSize(group: Group, hasLeader: out<boolean>, followerCount: out<integer>): void
```

## Parameters

- `group` (Group): Script group handle from CreateGroup or GetPedGroupIndex.
- `hasLeader` (out<boolean>): Output for whether the group has a leader.
- `followerCount` (out<integer>): Output count of followers in the group.

## Returns

No return value.

## Notes

Native contract only. The Lua binding cannot supply the required writable storage.

## Example

```lua
-- Writable storage is required by GetGroupSize.
```
