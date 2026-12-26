---
name: QueuePlayerActionGroupCodeAlternate
kind: native
category: PLAYER
status: stable
confidence: strong
---

# QueuePlayerActionGroupCodeAlternate

Passes a nonzero key to the action group manager with the alternate option.

```lua
QueuePlayerActionGroupCodeAlternate(groupId: integer, key: Hash): void
```

## Parameters

- `groupId` (integer): Existing action group.
- `key` (Hash): Lookup key for the selected registry. Its accepted keys are not known yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
QueuePlayerActionGroupCodeAlternate(0, key)
```
