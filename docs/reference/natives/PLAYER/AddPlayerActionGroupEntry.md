---
name: AddPlayerActionGroupEntry
kind: native
category: PLAYER
status: stable
confidence: strong
---

# AddPlayerActionGroupEntry

Registers a newly allocated action entry for the selected owner and nonzero key.

```lua
AddPlayerActionGroupEntry(ownerId: integer, key: Hash): void
```

## Parameters

- `ownerId` (integer): Identifier of the action group to update.
- `key` (Hash): Lookup key for the selected registry. Its accepted keys are not known yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddPlayerActionGroupEntry(0, key)
```
