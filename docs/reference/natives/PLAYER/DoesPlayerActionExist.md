---
name: DoesPlayerActionExist
kind: native
category: PLAYER
status: stable
confidence: verified
---

# DoesPlayerActionExist

Checks whether the ID still refers to a player action. Does not check whether it can be used now.

```lua
DoesPlayerActionExist(actionId: integer): boolean
```

## Parameters

- `actionId` (integer): Player action ID.

## Returns

True if the ID still identifies a player action, regardless of current usability.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesPlayerActionExist(0))
```
