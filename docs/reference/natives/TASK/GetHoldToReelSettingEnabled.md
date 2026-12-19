---
name: GetHoldToReelSettingEnabled
kind: native
category: TASK
status: stable
confidence: strong
---

# GetHoldToReelSettingEnabled

Reads the current hold-to-reel fishing setting as an integer.

```lua
GetHoldToReelSettingEnabled(): integer
```

## Returns

Returns the current hold-to-reel fishing setting as an integer.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetHoldToReelSettingEnabled())
```
