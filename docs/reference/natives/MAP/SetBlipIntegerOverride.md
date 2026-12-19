---
name: SetBlipIntegerOverride
kind: native
category: MAP
status: stable
confidence: strong
---

# SetBlipIntegerOverride

Enables or clears an integer override on a map blip and reports whether the blip was resolved.

```lua
SetBlipIntegerOverride(blipId: integer, enabled: boolean, value: integer): boolean
```

## Parameters

- `blipId` (integer): Handle of the map blip to update.
- `enabled` (boolean): True applies the override and false removes it.
- `value` (integer): Integer override to use when enabled.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SetBlipIntegerOverride(0, true, 0))
```
