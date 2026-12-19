---
name: SetPedCombatAttributeHash
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedCombatAttributeHash

Applies a combat attribute identified by hash.

```lua
SetPedCombatAttributeHash(ped: Ped, attributeHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `attributeHash` (Hash): Identifier of a combat attribute definition.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedCombatAttributeHash(PlayerPedId(), attributeHash)
```

See also: DoesEntityExist, IsEntityAPed
