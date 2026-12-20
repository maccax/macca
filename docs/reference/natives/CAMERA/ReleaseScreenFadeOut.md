---
name: ReleaseScreenFadeOut
kind: native
category: CAMERA
status: stable
confidence: verified
---

# ReleaseScreenFadeOut

Releases a fade: the picture comes back if nothing else asks for it.

```lua
ReleaseScreenFadeOut(requestId: integer, durationMs: integer): void
```

## Parameters

- `requestId` (integer): The number given to RequestScreenFadeOut.
- `durationMs` (integer): Duration of the fade back in milliseconds.

## Returns

No return value.

## Notes

Client only. Seen in game on 20/12/2026.

## Example

```lua
ReleaseScreenFadeOut(4201, 500)
```

See also: RequestScreenFadeOut, IsScreenFadedIn
