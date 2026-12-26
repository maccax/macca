---
name: SetPlayerActionAlternateTextOverride
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# SetPlayerActionAlternateTextOverride

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Overrides an alternate text associated with the action in the chosen scope.

```lua
SetPlayerActionAlternateTextOverride(actionScope: bytes[48], textRef: int64): void
```

## Parameters

- `actionScope` (bytes[48]): Full action scope with context and a nonzero key.
- `textRef` (int64): Managed action text reference.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- actionScope: full action scope with context and a nonzero key
-- textRef: managed action text reference
SetPlayerActionAlternateTextOverride(actionScope, textRef)
```
