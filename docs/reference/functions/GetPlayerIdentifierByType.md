---
name: GetPlayerIdentifierByType
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerIdentifierByType

Finds the first player identifier whose prefix matches the requested type.

```lua
GetPlayerIdentifierByType(serverId: PlayerId, idType: string): string?
```

## Parameters

- `serverId` (PlayerId): ID of the player on the server. Server-side lookups also accept a decimal string.
- `idType` (string): Identifier prefix without the colon, for example "license".

## Returns

First matching identifier, or nil.

## Notes

Server only.

## Example

```lua
local function findLicense(id)
    return GetPlayerIdentifierByType(id, "license")
end
```

See also: GetNumPlayerIdentifiers, GetPlayerIdentifier, GetPlayerIdentifiers
