---
name: AddPlayerActionAlternateMember
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# AddPlayerActionAlternateMember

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
