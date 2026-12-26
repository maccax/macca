---
name: GetFrameTime
kind: native
category: MISC
status: stable
confidence: strong
---

# GetFrameTime

Returns the duration of a game frame.

```lua
GetFrameTime(): number
```

## Returns

The duration of a game frame.

## Notes

Client only. The time unit or clock origin for this reading is not confirmed yet.

## Example

```lua
print(GetFrameTime())
```

See also: GetGameTimerNonScaledClipped, GetFrameCount
