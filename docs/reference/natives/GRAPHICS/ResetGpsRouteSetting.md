---
name: ResetGpsRouteSetting
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# ResetGpsRouteSetting

Clears the override for the selected GPS route setting. Other selectors are ignored.

```lua
ResetGpsRouteSetting(selector: integer): void
```

## Parameters

- `selector` (integer): Setting selector 0 or 1 to reset.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetGpsRouteSetting(0)
```
