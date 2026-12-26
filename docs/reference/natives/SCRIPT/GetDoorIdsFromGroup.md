---
name: GetDoorIdsFromGroup
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# GetDoorIdsFromGroup

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
