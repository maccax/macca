---
name: AddPlayerActionAlternateMember
kind: native
category: PLAYER
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddPlayerActionAlternateMember(0, 0)
```
