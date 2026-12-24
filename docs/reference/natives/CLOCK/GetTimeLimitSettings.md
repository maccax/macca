---
name: GetTimeLimitSettings
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetTimeLimitSettings

Returns the settings the game uses as time limits.

```lua
GetTimeLimitSettings(): (boolean, bytes[24])
```

## Returns

- `done` (boolean): Always true.
- `settings` (bytes[24]): The settings, whose units are unknown.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local done, settings = GetTimeLimitSettings()
print(done, settings)
```
