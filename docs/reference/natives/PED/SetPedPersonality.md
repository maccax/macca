---
name: SetPedPersonality
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedPersonality

Assigns a personality definition to the ped.

```lua
SetPedPersonality(ped: Ped, personalityHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `personalityHash` (Hash): Identifier of the personality definition.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedPersonality(PlayerPedId(), personalityHash)
```

See also: DoesEntityExist, IsEntityAPed
