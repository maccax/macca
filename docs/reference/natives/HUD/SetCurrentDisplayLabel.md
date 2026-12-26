---
name: SetCurrentDisplayLabel
kind: native
category: HUD
status: experimental
confidence: strong
---

# SetCurrentDisplayLabel

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Applies a managed label value to the current display record. The caller supplies a localized text object.

```lua
SetCurrentDisplayLabel(labelText: int64): void
```

## Parameters

- `labelText` (int64): Live localized text object.

## Returns

No return value.

## Notes

Client only. Closed: it needs an object that the game manages itself, which a script cannot make. A number in its place stops the game.
