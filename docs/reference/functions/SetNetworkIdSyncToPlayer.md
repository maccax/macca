---
name: SetNetworkIdSyncToPlayer
kind: function
category: NETWORK
status: stable
confidence: strong
---

# SetNetworkIdSyncToPlayer

Does nothing: Macca already shares the entities. Kept for the scripts that call it.

```lua
SetNetworkIdSyncToPlayer(id: integer, player: integer, sync: boolean): void
```

## Parameters

- `id` (integer): A network ID.
- `player` (integer): Read and ignored.
- `sync` (boolean): Read and ignored.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
SetNetworkIdSyncToPlayer(id, player, true)
```

See also: NetworkGetNetworkIdFromEntity
