---
name: ResetGameplayCamHeadingAndPitch
kind: native
category: CAM
status: stable
confidence: strong
---

# ResetGameplayCamHeadingAndPitch

Resets gameplay camera heading and pitch to their reference values.

```lua
ResetGameplayCamHeadingAndPitch(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetGameplayCamHeadingAndPitch()
```
