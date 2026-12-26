---
name: IsPlayerActionGroupValid
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# IsPlayerActionGroupValid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
