---
name: AddPlayerActionAlternateMember
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# AddPlayerActionAlternateMember

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds a member to a secondary player action list with room for sixteen members.

```lua
AddPlayerActionAlternateMember(actionId: integer, actionMember: int64): void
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
AddPlayerActionAlternateMember(actionId, actionMember)
```
