---
name: SetModularHudCentralTimeFormat
kind: native
category: MISC
status: stable
confidence: verified
---

# SetModularHudCentralTimeFormat

Selects the central timer format on the modular HUD without changing the timer value.

```lua
SetModularHudCentralTimeFormat(format: integer): void
```

## Parameters

- `format` (integer): Format code, 0 observed and 1 on initialization.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetModularHudCentralTimeFormat(0)
```
