---
name: RemovePedVehicleRequest
kind: native
category: AUDIO
status: stable
confidence: strong
---

# RemovePedVehicleRequest

Removes the ped's vehicle request by key. A zero or missing key is ignored.

```lua
RemovePedVehicleRequest(ped: Ped, key: integer): void
```

## Parameters

- `ped` (Ped): A ped in the world.
- `key` (integer): Nonzero key of the request to remove.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemovePedVehicleRequest(PlayerPedId(), 0)
```
