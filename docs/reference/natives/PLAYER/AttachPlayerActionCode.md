---
name: AttachPlayerActionCode
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# AttachPlayerActionCode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Attaches a nonzero code to a player action through the command queue.

```lua
AttachPlayerActionCode(actionId: integer, actionCode: Hash): void
```

## Parameters

- `actionId` (integer): Player action ID.
- `actionCode` (Hash): Key of the action associated with the target.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AttachPlayerActionCode(actionId, actionCode)
```
