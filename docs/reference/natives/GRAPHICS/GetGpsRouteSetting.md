---
name: GetGpsRouteSetting
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# GetGpsRouteSetting

Returns the selected GPS setting or its fallback value.

```lua
GetGpsRouteSetting(selector: integer): integer
```

## Parameters

- `selector` (integer): Select zero or one.

## Returns

Signed 32-bit result.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetGpsRouteSetting(0))
```
