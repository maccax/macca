---
name: IsScreenFadedOut
kind: native
category: CAM
status: stable
confidence: verified
---

# IsScreenFadedOut

Checks whether the screen is fully faded to black.

```lua
IsScreenFadedOut(): boolean
```

## Returns

true if the screen is fully faded to black, otherwise false.

## Notes

Client only.

## Example

```lua
print(IsScreenFadedOut())
```

See also: IsScreenFadedIn, IsScreenFadingOut
