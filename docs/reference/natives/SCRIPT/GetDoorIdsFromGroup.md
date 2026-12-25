---
name: GetDoorIdsFromGroup
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# GetDoorIdsFromGroup

Returns a managed collection of door identifiers for a group. Check the reference and then the count.

```lua
GetDoorIdsFromGroup(groupKey: Hash): int64
```

## Parameters

- `groupKey` (Hash): Door group key.

## Returns

Returns a managed collection of door identifiers for a group. Check the reference and then the count.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupKey: door group key
print(GetDoorIdsFromGroup(groupKey))
```
