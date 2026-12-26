---
name: GetTargetFrameRate
kind: native
category: CLOCK
status: stable
confidence: verified
---

# GetTargetFrameRate

Returns the target frame rate in whole frames per second from the configured interval.

```lua
GetTargetFrameRate(): integer
```

## Returns

The target frame rate, in whole frames per second.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetTargetFrameRate())
```
