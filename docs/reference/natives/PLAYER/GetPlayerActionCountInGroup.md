---
name: GetPlayerActionCountInGroup
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerActionCountInGroup

Returns the number of action entries in the group, or zero if the group is missing.

```lua
GetPlayerActionCountInGroup(groupId: integer): integer
```

## Parameters

- `groupId` (integer): Player action group identifier.

## Returns

An integer field from the resolved player action group.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPlayerActionCountInGroup(0))
```
