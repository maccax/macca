---
name: IsNightTime
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# IsNightTime

Returns true when the current day phase is at most 0.25 or at least 0.75.

```lua
IsNightTime(): boolean
```

## Returns

True if the current day phase is at most 0.25 or at least 0.75.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsNightTime())
```
