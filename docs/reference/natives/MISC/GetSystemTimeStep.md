---
name: GetSystemTimeStep
kind: native
category: MISC
status: stable
confidence: strong
---

# GetSystemTimeStep

Returns the current system time step.

```lua
GetSystemTimeStep(): number
```

## Returns

The current system time step.

## Notes

Client only. The time unit or clock origin for this reading is not confirmed yet.

## Example

```lua
print(GetSystemTimeStep())
```

See also: GetSystemTime, GET_GAME_TIMER
