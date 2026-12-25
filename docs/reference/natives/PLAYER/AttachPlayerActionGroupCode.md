---
name: AttachPlayerActionGroupCode
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# AttachPlayerActionGroupCode

Attaches a code to an existing action group through a deferred command.

```lua
AttachPlayerActionGroupCode(groupId: integer, actionCode: Hash): void
```

## Parameters

- `groupId` (integer): Action group ID.
- `actionCode` (Hash): Nonzero key associated with the action.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: action group ID
-- actionCode: nonzero key associated with the action
AttachPlayerActionGroupCode(groupId, actionCode)
```
