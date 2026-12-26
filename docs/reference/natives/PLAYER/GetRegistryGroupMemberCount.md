---
name: GetRegistryGroupMemberCount
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetRegistryGroupMemberCount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
