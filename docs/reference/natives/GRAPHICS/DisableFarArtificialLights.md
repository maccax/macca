---
name: DisableFarArtificialLights
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# DisableFarArtificialLights

Controls suppression of distant artificial lights.

```lua
DisableFarArtificialLights(disabled: boolean): void
```

## Parameters

- `disabled` (boolean): True suppresses distant artificial lighting and false allows it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DisableFarArtificialLights(true)
```

See also: DrawLightWithRange, BlockPickupObjectLight, SetLightsColorForEntity, SetLightsIntensityForEntity
