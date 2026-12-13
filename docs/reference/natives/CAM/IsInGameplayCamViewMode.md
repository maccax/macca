---
name: IsInGameplayCamViewMode
kind: native
category: CAM
status: stable
confidence: verified
---

# IsInGameplayCamViewMode

Checks whether the gameplay camera currently uses the requested view mode.

```lua
IsInGameplayCamViewMode(mode: integer): boolean
```

## Parameters

- `mode` (integer): Gameplay camera view mode, 0, 1 or 2. A scripted override can affect the effective view.

## Returns

true if the gameplay camera currently uses the requested view mode, otherwise false.

## Notes

Client only. A base mode of 2 and an effective first-person view are separate states. Read IsFirstPersonCameraActive to check the actual view.

## Example

```lua
for mode = 0, 2 do
    if IsInGameplayCamViewMode(mode) then print(mode) end
end
```

See also: SetGameplayCamBaseViewMode, IsFirstPersonCameraActive
