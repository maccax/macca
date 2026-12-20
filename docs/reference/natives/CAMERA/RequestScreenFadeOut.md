---
name: RequestScreenFadeOut
kind: native
category: CAMERA
status: stable
confidence: verified
---

# RequestScreenFadeOut

Fades the screen out to a colour, black by default.

```lua
RequestScreenFadeOut(requestId: integer, durationMs: integer, red: integer = 0, green: integer = 0, blue: integer = 0, option: boolean = false): void
```

## Parameters

- `requestId` (integer): A positive number of your own, always the same for the same script.
- `durationMs` (integer): Duration of the fade in milliseconds; 0 at once.
- `red` (integer): Red of the colour, 0 to 255.
- `green` (integer): Green of the colour.
- `blue` (integer): Blue of the colour.
- `option` (boolean): Unknown; false in game.

## Returns

No return value.

## Notes

Client only. Each request counts: the picture comes back when every request has been released. Release yours when your resource stops. Seen in game on 20/12/2026.

## Example

```lua
RequestScreenFadeOut(4201, 500)
while not IsScreenFadedOut() do Wait(0) end
ReleaseScreenFadeOut(4201, 500)
```

See also: ReleaseScreenFadeOut, IsScreenFadedOut, IsScreenFadingOut
