---
name: GET_GAME_TIMER
kind: native
category: MISC
status: stable
confidence: strong
---

# GET_GAME_TIMER

Returns the game timer in milliseconds.

```lua
GET_GAME_TIMER(): integer
```

## Returns

The game timer in milliseconds.

## Notes

Client only. The registered game-native name is uppercase. GetGameTimer is a separate layer entry.

## Example

```lua
print(GET_GAME_TIMER())
```

See also: GetSystemTimeStep, GetGameTimerNonScaledClipped
