---
name: SetNetworkIdExistsOnAllMachines
kind: function
category: NETWORK
status: stable
confidence: strong
---

# SetNetworkIdExistsOnAllMachines

Does nothing: Macca already shares the entities. Kept for the scripts that call it.

```lua
SetNetworkIdExistsOnAllMachines(id: integer, exists: boolean): void
```

## Parameters

- `id` (integer): A network ID.
- `exists` (boolean): Read and ignored.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
SetNetworkIdExistsOnAllMachines(id, true)
```

See also: NetworkGetNetworkIdFromEntity
