---
name: IsPlayerActionCodeRegistered
kind: native
category: PLAYER
status: stable
confidence: probable
---

# IsPlayerActionCodeRegistered

Checks an ID with the player action manager.

```lua
IsPlayerActionCodeRegistered(actionId: integer): boolean
```

## Parameters

- `actionId` (integer): ID to look up in the action manager.

## Returns

The outcome of the test described here.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerActionCodeRegistered(0))
```
