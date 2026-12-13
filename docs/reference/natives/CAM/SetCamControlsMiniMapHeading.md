---
name: SetCamControlsMiniMapHeading
kind: native
category: CAM
status: experimental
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

Client only.

See also: SetBlipScale, TriggerSonarBlip
