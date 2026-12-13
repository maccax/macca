---
name: GetGameTimer
kind: function
category: MISC
status: stable
confidence: verified
---

# GetGameTimer

Reads elapsed game time or the resource clock when running without a game host.

```lua
GetGameTimer(): integer
```

## Returns

Elapsed milliseconds.

## Notes

Client and server. This layer name and the game native GET_GAME_TIMER are separately callable.

## Example

```lua
local start = GetGameTimer()
SetTimeout(250, function() print(GetGameTimer() - start) end)
```

See also: GET_GAME_TIMER, GetNetworkTime
