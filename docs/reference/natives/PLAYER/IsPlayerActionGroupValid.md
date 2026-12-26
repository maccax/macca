---
name: IsPlayerActionGroupValid
kind: native
category: PLAYER
status: stable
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

True if the ID still refers to a player action group.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerActionGroupValid(0))
```
