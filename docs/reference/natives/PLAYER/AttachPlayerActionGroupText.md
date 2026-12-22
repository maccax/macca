---
name: AttachPlayerActionGroupText
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# AttachPlayerActionGroupText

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
