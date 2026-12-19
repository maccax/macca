---
name: SetBlipBooleanOverride
kind: native
category: MAP
status: stable
confidence: strong
---

# SetBlipBooleanOverride

Enables or clears a boolean override on a map blip. The third argument supplies the overridden state.

```lua
SetBlipBooleanOverride(blipId: integer, enabled: boolean, value: boolean): boolean
```

## Parameters

- `blipId` (integer): Handle of the map blip to update.
- `enabled` (boolean): True applies the override and false removes it.
- `value` (boolean): Boolean state to use while the override is active.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SetBlipBooleanOverride(0, true, true))
```
