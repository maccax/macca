---
name: GetPlayerIdentifier
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerIdentifier

Reads one identifier in the player's list.

```lua
GetPlayerIdentifier(serverId: PlayerId, index: integer = 0): string?
```

## Parameters

- `serverId` (PlayerId): ID of the player on the server. Server-side lookups also accept a decimal string.
- `index` (integer): Zero-based position in the requested list. Default is 0.

## Returns

Identifier string, or nil if unavailable.

## Notes

Server only. The first is macca:<id>, proved by the key of the player's PC and the same on every server; the last is ip:<address>, which two players of one home share. A player without a valid key only has the address.

## Example

```lua
local id = GetPlayerFromIndex(0)
if id then print(GetPlayerIdentifier(id, 0)) end
```

See also: GetNumPlayerIdentifiers, GetPlayerIdentifiers, GetPlayerIdentifierByType
