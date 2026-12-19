---
name: SetPausemapCoordsWithRadius
kind: native
category: MAP
status: stable
confidence: verified
---

# SetPausemapCoordsWithRadius

Centers the pause map on a world position at the requested radius.

```lua
SetPausemapCoordsWithRadius(center: vector3, radius: number, mapOption: boolean = true): void
```

## Parameters

- `center` (vector3): World-space location as x, y and z in world distance units.
- `radius` (number): Search or effect radius in world distance units, measured from the center. Observed examples include 1500.
- `mapOption` (boolean): Switch forwarded to the marker or map operation. Its visual effect remains unconfirmed. Observed examples include true.

## Returns

No direct return value.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPausemapCoordsWithRadius(GetEntityCoords(PlayerPedId()), 1.0)
```
