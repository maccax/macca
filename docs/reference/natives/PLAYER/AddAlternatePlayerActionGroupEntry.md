---
name: AddAlternatePlayerActionGroupEntry
kind: native
category: PLAYER
status: stable
confidence: verified
---

# AddAlternatePlayerActionGroupEntry

Adds an alternate entry to the action group. A zero key is ignored.

```lua
AddAlternatePlayerActionGroupEntry(actionGroup: integer, actionEntry: integer): void
```

## Parameters

- `actionGroup` (integer): Action group ID.
- `actionEntry` (integer): Nonzero key to add to the group.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddAlternatePlayerActionGroupEntry(0, 0)
```
