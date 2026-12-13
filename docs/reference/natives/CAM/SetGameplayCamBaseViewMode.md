---
name: SetGameplayCamBaseViewMode
kind: native
category: CAM
status: stable
confidence: verified
---

# SetGameplayCamBaseViewMode

Selects the base view mode for the gameplay camera.

```lua
SetGameplayCamBaseViewMode(mode: integer): void
```

## Parameters

- `mode` (integer): Gameplay camera view mode, 0, 1 or 2. A scripted override can affect the effective view.

## Returns

No return value.

## Notes

Client only. A base mode of 2 and an effective first-person view are separate states. Read IsFirstPersonCameraActive to check the actual view.

## Example

```lua
SetGameplayCamBaseViewMode(2)
```

See also: IsGameplayCamRendering, IsInGameplayCamViewMode
