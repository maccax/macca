---
name: SetGpsRouteSetting
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetGpsRouteSetting

Overrides one of two local GPS settings. Only zero and one are accepted.

```lua
SetGpsRouteSetting(selector: integer, value: integer): void
```

## Parameters

- `selector` (integer): Select zero or one.
- `value` (integer): Local value overriding the fallback.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetGpsRouteSetting(0, 0)
```
