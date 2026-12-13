---
name: SetPedPersonality
kind: native
category: PED
status: experimental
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

Client only.

See also: DoesEntityExist, IsEntityAPed
