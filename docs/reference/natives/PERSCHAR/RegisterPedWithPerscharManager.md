---
name: RegisterPedWithPerscharManager
kind: native
category: PERSCHAR
status: stable
confidence: strong
---

# RegisterPedWithPerscharManager

Stores the resolved ped in shared persistent-character state.

```lua
RegisterPedWithPerscharManager(ped: Ped): void
```

## Parameters

- `ped` (Ped): Ped receiving the operation.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RegisterPedWithPerscharManager(PlayerPedId())
```
