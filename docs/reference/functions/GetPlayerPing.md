---
name: GetPlayerPing
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerPing

Supplies the compatibility value for player latency.

```lua
GetPlayerPing(serverId: PlayerId): integer
```

## Parameters

- `serverId` (PlayerId): Player ID accepted for compatibility. The value is ignored.

## Returns

Always 0 milliseconds in this implementation.

## Notes

Server only.

## Example

```lua
print(GetPlayerPing(1))
```

See also: GetPlayerName
