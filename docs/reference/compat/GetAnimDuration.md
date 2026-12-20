---
name: GetAnimDuration
kind: function
category: STREAMING
status: stable
confidence: verified
---

# GetAnimDuration

Gives the length of an animation.

```lua
GetAnimDuration(dict: string, clip: string): number
```

## Parameters

- `dict` (string): A loaded animation dictionary.
- `clip` (string): The name of the clip.

## Returns

Its length in seconds, or 0 when the dictionary is not loaded.

## Notes

Client only. From macca-compat.dll, for converted scripts: the game has nothing for it. Seen in game on 20/12/2026.

## Example

```lua
local seconds = GetAnimDuration(dict, clip)
Wait(math.floor(seconds * 1000))
```
