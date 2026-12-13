---
name: IsPlayerAceAllowed
kind: function
category: PLAYER
status: stable
confidence: verified
---

# IsPlayerAceAllowed

Answers the player permission query using player existence in this version.

```lua
IsPlayerAceAllowed(serverId: PlayerId, permission: string): boolean
```

## Parameters

- `serverId` (PlayerId): ID of the player on the server. Server-side lookups also accept a decimal string.
- `permission` (string): Permission name accepted for compatibility. Its value is currently ignored.

## Returns

true for any known player. The permission string is ignored.

## Notes

Server only.

## Example

```lua
local function hasPermission(id)
    return IsPlayerAceAllowed(id, "example.open")
end
```

See also: GetPlayerName
