---
name: GetPlayerActionControlId
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetPlayerActionControlId

Looks up the control code for the player's action. Returns zero if the player lookup fails.

```lua
GetPlayerActionControlId(playerId: integer): integer
```

## Parameters

- `playerId` (integer): Identifies the player whose state is accessed.

## Returns

A value of type integer.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPlayerActionControlId(0))
```
