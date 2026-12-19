---
name: GetPlayerFromStateBagName
kind: function
category: PLAYER
status: stable
confidence: verified
---

# GetPlayerFromStateBagName

Finds the player of a state.

```lua
GetPlayerFromStateBagName(stateName: string): integer
```

## Parameters

- `stateName` (string): The name of a state: 'player:3', 'entity:16777223' or 'global'.

## Returns

On the server, their number, or 0. On the client, their index, or -1 when they are not in your world.

## Notes

Client and server.

## Example

```lua
AddStateBagChangeHandler('job', 'player:', function(stateName, key, value)
    print(GetPlayerFromStateBagName(stateName), value)
end)
```

See also: GetEntityFromStateBagName, AddStateBagChangeHandler
