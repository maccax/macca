---
name: DisableFarArtificialLights
kind: native
category: GRAPHICS
status: experimental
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

Client only.

See also: DrawLightWithRange, BlockPickupObjectLight, SetLightsColorForEntity, SetLightsIntensityForEntity
