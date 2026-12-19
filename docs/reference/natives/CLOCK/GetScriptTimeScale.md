---
name: GetScriptTimeScale
kind: native
category: CLOCK
status: stable
confidence: verified
---

# GetScriptTimeScale

Returns the shared time scale used during changes in game speed.

```lua
GetScriptTimeScale(): number
```

## Returns

Returns a shared floating-point time setting used during time-scale changes.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptTimeScale())
```
