---
name: DoScreenFadeIn
kind: function
category: CAMERA
status: stable
confidence: verified
---

# DoScreenFadeIn

Brings the picture back after DoScreenFadeOut.

```lua
DoScreenFadeIn(duration: integer): void
```

## Parameters

- `duration` (integer): Duration in milliseconds.

## Returns

No return value.

## Notes

Client only. Does nothing when this resource did not ask for black. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
DoScreenFadeIn(500)
```

See also: DoScreenFadeOut
