---
name: GetPlayerActionAtIndex
kind: native
category: PLAYER
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPlayerActionAtIndex(0, 0))
```
