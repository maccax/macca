---
name: SetPlayerActionTextOverride
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetPlayerActionTextOverride

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Overrides an action's text for an entity, a position or the shared scope.

```lua
SetPlayerActionTextOverride(actionScope: bytes[48], actionTextRef: int64): void
```

## Parameters

- `actionScope` (bytes[48]): Nonzero action key at the start, optional entity at offset 4 and position at offset 32. Without an entity or position, uses the shared setting.
- `actionTextRef` (int64): Valid managed text reference, distinct from a raw string.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPlayerActionTextOverride(actionScope, actionTextRef)
```
