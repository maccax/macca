---
name: GetPlayerActionAtIndex
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetPlayerActionAtIndex

Returns the action ID at the given group index. Stale or out-of-range entries return zero.

```lua
GetPlayerActionAtIndex(groupId: integer, entryIndex: integer): integer
```

## Parameters

- `groupId` (integer): Player action group identifier.
- `entryIndex` (integer): Zero-based index below the number of entries.

## Returns

integer value.

## Notes

Experimental client call.
