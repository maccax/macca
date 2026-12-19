---
name: IsScreenFadingIn
kind: native
category: CAM
status: stable
confidence: verified
---

# IsScreenFadingIn

Checks whether the screen is currently fading in from black.

```lua
IsScreenFadingIn(): boolean
```

## Returns

True if the screen is currently fading in from black.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsScreenFadingIn())
```

See also: IsScreenFadedIn, IsScreenFadingOut, IsScreenFadedOut
