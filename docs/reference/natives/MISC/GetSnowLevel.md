---
name: GetSnowLevel
kind: native
category: MISC
status: stable
confidence: strong
---

# GetSnowLevel

Reads the current snow level.

```lua
GetSnowLevel(): number
```

## Returns

Current precipitation level as a real number. Absolute calibration is not confirmed yet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetSnowLevel())
```
