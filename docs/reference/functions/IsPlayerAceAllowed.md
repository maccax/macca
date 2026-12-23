---
name: IsPlayerAceAllowed
kind: function
category: PLAYER
status: stable
confidence: verified
---

# IsPlayerAceAllowed

Tells whether a player has a right given in the .cfg files.

```lua
IsPlayerAceAllowed(playerId: integer|string, object: string): boolean
```

## Parameters

- `playerId` (integer or string): ID of the player on the server.
- `object` (string): The right to check: a name of your own, or command.<name> for a command.

## Returns

true when an add_ace of the server allows it to this player or to one of their groups.

## Notes

Server only. In the .cfg: add_ace group.admin garage.admin allow, then add_principal identifier.macca:... group.admin. false for a player who is not connected. It answers from playerConnecting on: a guest list or a queue can use it.

## Example

```lua
RegisterNetEvent('garage:open', function()
    if IsPlayerAceAllowed(source, 'garage.admin') then TriggerClientEvent('garage:menu', source) end
end)
```

See also: IsPrincipalAceAllowed
