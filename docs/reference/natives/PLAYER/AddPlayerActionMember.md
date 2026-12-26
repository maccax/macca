---
name: AddPlayerActionMember
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# AddPlayerActionMember

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds a member to a player action if the list has fewer than sixteen members.

```lua
AddPlayerActionMember(actionId: integer, actionMember: int64): void
```

## Parameters

- `actionId` (integer): Player action ID.
- `actionMember` (int64): Managed eight-byte reference to the action member.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AddPlayerActionMember(actionId, actionMember)
```
