---
name: RemovePlayerActionAlternateMember
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# RemovePlayerActionAlternateMember

Removes one member from the secondary list of a player action. Order may change.

```lua
RemovePlayerActionAlternateMember(actionId: integer, actionMember: int64): void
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
RemovePlayerActionAlternateMember(actionId, actionMember)
```
