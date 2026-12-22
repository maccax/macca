---
name: ClearPlayerActionTextOverride
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# ClearPlayerActionTextOverride

Clears the action's custom text within the selected scope.

```lua
ClearPlayerActionTextOverride(actionScope: bytes[48]): void
```

## Parameters

- `actionScope` (bytes[48]): Nonzero action key at the start, optional entity at offset 4 and position at offset 32. Without an entity or position, uses the shared setting.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearPlayerActionTextOverride(actionScope)
```
