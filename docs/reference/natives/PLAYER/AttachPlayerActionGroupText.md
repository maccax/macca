---
name: AttachPlayerActionGroupText
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# AttachPlayerActionGroupText

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds a managed text entry to a player action group.

```lua
AttachPlayerActionGroupText(playerActionGroup: integer, actionTextRef: int64): void
```

## Parameters

- `playerActionGroup` (integer): ID of an existing action group.
- `actionTextRef` (int64): Valid managed text reference, distinct from a raw string.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AttachPlayerActionGroupText(playerActionGroup, actionTextRef)
```
