---
name: SetAmbientPopulationChannelEnabled
kind: native
category: POPULATION
status: stable
confidence: verified
---

# SetAmbientPopulationChannelEnabled

Enables or disables an ambient population channel. Enabling it clears its pending state.

```lua
SetAmbientPopulationChannelEnabled(enabled: boolean, channel: integer): void
```

## Parameters

- `enabled` (boolean): True requests the enabled state and false the disabled state.
- `channel` (integer): Population channel from zero to three.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAmbientPopulationChannelEnabled(true, 0)
```
