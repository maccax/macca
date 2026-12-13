---
name: GetGameplayCamRelativePitch
kind: native
category: CAM
status: stable
confidence: strong
---

# GetGameplayCamRelativePitch

Returns the gameplay camera’s relative vertical angle.

```lua
GetGameplayCamRelativePitch(): number
```

## Returns

The gameplay camera’s relative vertical angle.

## Notes

Client only. The angular unit at this call boundary is unconfirmed.

## Example

```lua
print(GetGameplayCamRelativePitch())
```

See also: GetGameplayCamRot, GetGameplayCamRelativeHeading
