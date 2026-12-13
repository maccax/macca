---
name: GetNumPlayerIdentifiers
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetNumPlayerIdentifiers

Counts identifiers associated with one player.

```lua
GetNumPlayerIdentifiers(serverId: PlayerId): integer
```

## Parameters

- `serverId` (PlayerId): ID of the player on the server. Server-side lookups also accept a decimal string.

## Returns

Identifier count, or 0 for an unknown player.

## Notes

Server only.

## Example

```lua
local id = GetPlayerFromIndex(0)
if id then print(GetNumPlayerIdentifiers(id)) end
```

See also: GetPlayerIdentifier, GetPlayerIdentifiers, GetPlayerIdentifierByType
