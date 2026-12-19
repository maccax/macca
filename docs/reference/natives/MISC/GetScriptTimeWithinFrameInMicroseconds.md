---
name: GetScriptTimeWithinFrameInMicroseconds
kind: native
category: MISC
status: stable
confidence: strong
---

# GetScriptTimeWithinFrameInMicroseconds

Measures elapsed script time within the current frame in microseconds.

```lua
GetScriptTimeWithinFrameInMicroseconds(): number
```

## Returns

Elapsed microseconds since the frame's script timing origin.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptTimeWithinFrameInMicroseconds())
```
