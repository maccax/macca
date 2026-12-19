---
name: SetPedHealthConfig
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedHealthConfig

Assigns a health configuration to the ped.

```lua
SetPedHealthConfig(ped: Ped, healthConfigHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `healthConfigHash` (Hash): Identifier of a health configuration.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedHealthConfig(PlayerPedId(), healthConfigHash)
```

See also: DoesEntityExist, IsEntityAPed
