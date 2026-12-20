---
name: SetNetworkIdCanMigrate
kind: function
category: NETWORK
status: stable
confidence: strong
---

# SetNetworkIdCanMigrate

Does nothing: Macca already shares the entities. Kept for the scripts that call it.

```lua
SetNetworkIdCanMigrate(id: integer, can: boolean): void
```

## Parameters

- `id` (integer): A network ID.
- `can` (boolean): Read and ignored.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
SetNetworkIdCanMigrate(id, true)
```

See also: NetworkGetNetworkIdFromEntity
