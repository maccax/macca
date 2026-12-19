---
name: IsScreenFadedIn
kind: native
category: CAM
status: stable
confidence: verified
---

# IsScreenFadedIn

Checks whether the screen has finished fading in.

```lua
IsScreenFadedIn(): boolean
```

## Returns

True if the screen has finished fading in.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsScreenFadedIn())
```

See also: IsScreenFadingOut, IsScreenFadingIn, IsScreenFadedOut
