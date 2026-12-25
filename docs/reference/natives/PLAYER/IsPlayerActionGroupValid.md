---
name: IsPlayerActionGroupValid
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# IsPlayerActionGroupValid

Checks whether the ID still resolves to a player action group.

```lua
IsPlayerActionGroupValid(groupId: integer): boolean
```

## Parameters

- `groupId` (integer): Action group ID.

## Returns

Checks whether the ID still resolves to a player action group.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: action group ID
print(IsPlayerActionGroupValid(groupId))
```
