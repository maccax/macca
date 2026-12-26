---
name: ResetGpsRouteSetting
kind: native
category: GRAPHICS
status: experimental
confidence: verified
---

# ResetGpsRouteSetting

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears the override for the selected GPS route setting. Other selectors are ignored.

```lua
ResetGpsRouteSetting(selector: integer): void
```

## Parameters

- `selector` (integer): Setting selector 0 or 1 to reset.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ResetGpsRouteSetting(selector)
```
