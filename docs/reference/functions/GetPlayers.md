---
name: GetPlayers
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayers

Lists server IDs of connected players.

```lua
GetPlayers(): string[]
```

## Returns

Array of IDs encoded as decimal strings.

## Notes

Server only.

## Example

```lua
for _, id in ipairs(GetPlayers()) do print(id, GetPlayerName(id)) end
```

See also: GetPlayerName, GetPlayerFromIndex
