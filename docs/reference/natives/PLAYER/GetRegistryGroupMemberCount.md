---
name: GetRegistryGroupMemberCount
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetRegistryGroupMemberCount

Returns the number of members in the group in the second registry.

```lua
GetRegistryGroupMemberCount(groupKey: integer): integer
```

## Parameters

- `groupKey` (integer): Group key in the second loaded registry.

## Returns

Returns the number of members in the group in the second registry.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetRegistryGroupMemberCount(groupKey)
```
