---
name: AttachPlayerActionGroupText
kind: native
category: PLAYER
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AttachPlayerActionGroupText(0, 0)
```
