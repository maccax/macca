---
name: GetRealWorldTime
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetRealWorldTime

Returns the real-world clock value reported by the game.

```lua
GetRealWorldTime(): uint32
```

## Returns

The real-world clock value reported by the game.

## Notes

Client only. The time unit or clock origin for this reading is not confirmed yet.

## Example

```lua
print(GetRealWorldTime())
```

See also: GetFrameCount, GetUnixTimeSeconds
