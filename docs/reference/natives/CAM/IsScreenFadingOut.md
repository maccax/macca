---
name: IsScreenFadingOut
kind: native
category: CAM
status: stable
confidence: verified
---

# IsScreenFadingOut

Checks whether the screen is currently fading to black.

```lua
IsScreenFadingOut(): boolean
```

## Returns

True if the screen is currently fading to black.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsScreenFadingOut())
```

See also: IsScreenFadedIn, IsScreenFadingIn, IsScreenFadedOut
