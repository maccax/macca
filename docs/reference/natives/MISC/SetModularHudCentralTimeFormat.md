---
name: SetModularHudCentralTimeFormat
kind: native
category: MISC
status: experimental
confidence: verified
---

# SetModularHudCentralTimeFormat

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Selects the central timer format on the modular HUD without changing the timer value.

```lua
SetModularHudCentralTimeFormat(format: integer): void
```

## Parameters

- `format` (integer): Format code, 0 observed and 1 on initialization.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- format: format code, 0 observed and 1 on initialization
SetModularHudCentralTimeFormat(format)
```
