---
name: GetPlayerIdentifiers
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerIdentifiers

Lists all identifiers associated with a player.

```lua
GetPlayerIdentifiers(serverId: PlayerId): string[]
```

## Parameters

- `serverId` (PlayerId): ID of the player on the server. Server-side lookups also accept a decimal string.

## Returns

Array of identifier strings, empty for an unknown player.

## Notes

Server only.

## Example

```lua
local id = GetPlayerFromIndex(0)
if id then print(#GetPlayerIdentifiers(id)) end
```

See also: GetNumPlayerIdentifiers, GetPlayerIdentifier, GetPlayerIdentifierByType
