---
name: Unnamed_15153
kind: native
category: SCRIPT
status: experimental
confidence: guess
---

# Unnamed_15153

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a managed result for a selection. Only the lowest five bits of the first selector are passed on.

```lua
Unnamed_15153(selector: integer, index: integer, enabled: boolean): managed reference
```

## Parameters

- `selector` (integer): Selects a variant or field for this operation. Seen in the game: 1.
- `index` (integer): Index into the selected sequence. The upper bound depends on the sequence. Seen in the game: 0.
- `enabled` (boolean): True requests the enabled state and false the disabled state. Seen in the game: 0.

## Returns

A managed object reference owned by the script runtime.

## Notes

A complete Lua binding is unavailable.

Nobody knows its real name yet: `Unnamed_15153` is a placeholder. An idea? Open an issue.
