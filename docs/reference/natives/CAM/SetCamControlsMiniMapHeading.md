---
name: SetCamControlsMiniMapHeading
kind: native
category: CAM
status: stable
confidence: strong
---

# SetCamControlsMiniMapHeading

Controls whether a scripted camera determines the minimap heading.

```lua
SetCamControlsMiniMapHeading(camera: Cam, enabled: boolean): void
```

## Parameters

- `camera` (Cam): Live scripted camera handle obtained from camera creation.
- `enabled` (boolean): True enables the named behaviour and false disables it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- the small map turns with this camera
local function mapFollows(cam)
    SetCamControlsMiniMapHeading(cam, true)
end
```

See also: SetBlipScale, TriggerSonarBlip
