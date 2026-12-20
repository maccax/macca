---
name: NetworkDoesEntityExistWithNetworkId
kind: function
category: NETWORK
status: stable
confidence: strong
---

# NetworkDoesEntityExistWithNetworkId

Tells whether the entity of this network ID is here.

```lua
NetworkDoesEntityExistWithNetworkId(id: integer): boolean
```

## Parameters

- `id` (integer): A network ID.

## Returns

true when it is here.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
print(NetworkDoesEntityExistWithNetworkId(id))
```

See also: NetworkDoesNetworkIdExist
