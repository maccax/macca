---
name: RemovePedVehicleRequest
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# RemovePedVehicleRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
RemovePedVehicleRequest(ped, key)
```
