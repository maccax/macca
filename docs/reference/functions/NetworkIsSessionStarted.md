---
name: NetworkIsSessionStarted
kind: function
category: NETWORK
status: stable
confidence: strong
---

# NetworkIsSessionStarted

Tells that the player is in the session: a script only runs once they are.

```lua
NetworkIsSessionStarted(): boolean
```

## Returns

Always true.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
while not NetworkIsSessionStarted() do Wait(0) end
```

See also: NetworkGetNetworkIdFromEntity
