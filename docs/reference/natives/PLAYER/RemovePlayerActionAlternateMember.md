---
name: RemovePlayerActionAlternateMember
kind: native
category: PLAYER
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemovePlayerActionAlternateMember(0, 0)
```
