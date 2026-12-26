---
name: SetPlayerActionTargetOverride
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetPlayerActionTargetOverride

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Overrides an action target with a point or an entity and its spatial settings.

```lua
SetPlayerActionTargetOverride(actionScope: bytes[48], actionDestination: bytes[64]): void
```

## Parameters

- `actionScope` (bytes[48]): Nonzero action key at the start, optional entity at offset 4 and position at offset 32. Without an entity or position, uses the shared setting.
- `actionDestination` (bytes[64]): Position at the start, entity at offset 16, related vector at offset 32 and options at offsets 48, 52 and 56.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPlayerActionTargetOverride(actionScope, actionDestination)
```
