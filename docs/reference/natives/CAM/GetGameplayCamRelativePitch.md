---
name: GetGameplayCamRelativePitch
kind: native
category: CAM
status: stable
confidence: strong
---

# GetGameplayCamRelativePitch

Returns the gameplay camera's relative vertical angle.

```lua
GetGameplayCamRelativePitch(): number
```

## Returns

The gameplay camera's relative vertical angle.

## Notes

Client only. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
print(GetGameplayCamRelativePitch())
```

See also: GetGameplayCamRot, GetGameplayCamRelativeHeading
