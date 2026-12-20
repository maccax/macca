---
name: DoScreenFadeOut
kind: function
category: CAMERA
status: stable
confidence: verified
---

# DoScreenFadeOut

Fades the screen to black.

```lua
DoScreenFadeOut(duration: integer): void
```

## Parameters

- `duration` (integer): Duration in milliseconds.

## Returns

No return value.

## Notes

Client only. One request per resource: the picture comes back when nobody asks for black any more. A resource that stops gives it back. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
DoScreenFadeOut(500)
while not IsScreenFadedOut() do Wait(0) end
```

See also: DoScreenFadeIn, IsScreenFadedOut, IsScreenFadedIn
