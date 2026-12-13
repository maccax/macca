---
name: SetPausemapCoordsWithRadius
kind: native
category: MAP
status: experimental
confidence: probable
---

# SetPausemapCoordsWithRadius

Centers the pause map on a world position at the requested radius.

```lua
SetPausemapCoordsWithRadius(center: vector3, radius: number, mapOption: boolean): void
```

## Parameters

- `center` (vector3): World-space location as x, y and z in world distance units.
- `radius` (number): Search or effect radius in world distance units, measured from the center. Observed examples include 1500.
- `mapOption` (boolean): Switch forwarded to the marker or map operation. Its visual effect remains unconfirmed. Observed examples include true.

## Returns

No direct return value.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
