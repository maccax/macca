---
name: GetTimeLimitSettings
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetTimeLimitSettings

Copies twenty-four bytes of time limit settings to the output and returns true. Their units are unknown.

```lua
GetTimeLimitSettings(): (boolean, bytes[24])
```

## Returns

- `result` (boolean): result
- `result` (bytes[24]): result

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, result = GetTimeLimitSettings()
print(result, result)
```
