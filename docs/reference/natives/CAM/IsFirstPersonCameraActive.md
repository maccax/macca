---
name: IsFirstPersonCameraActive
kind: native
category: CAM
status: stable
confidence: strong
---

# IsFirstPersonCameraActive

Checks whether the effective view is first person.

```lua
IsFirstPersonCameraActive(option1: boolean = true, option2: boolean = false, option3: boolean = false): boolean
```

## Parameters

- `option1` (boolean): Additional option. Its gameplay effect remains unknown. Default is true.
- `option2` (boolean): Additional option. Its gameplay effect remains unknown. Default is false.
- `option3` (boolean): Additional option. Its gameplay effect remains unknown. Default is false.

## Returns

true if the effective view is first person, otherwise false.

## Notes

Client only. The observed combination is true, false, false. The separate effects of the three switches are not confirmed yet.

## Example

```lua
print(IsFirstPersonCameraActive())
```

See also: IsInGameplayCamViewMode, ClearGameplayCamScriptState
