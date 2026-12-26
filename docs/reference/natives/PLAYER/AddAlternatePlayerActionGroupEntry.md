---
name: AddAlternatePlayerActionGroupEntry
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# AddAlternatePlayerActionGroupEntry

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
AddAlternatePlayerActionGroupEntry(actionGroup, actionEntry)
```
