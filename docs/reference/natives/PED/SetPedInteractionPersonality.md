---
name: SetPedInteractionPersonality
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedInteractionPersonality

Assigns an interaction personality to the ped.

```lua
SetPedInteractionPersonality(ped: Ped, personalityHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `personalityHash` (Hash): Identifier of the personality definition.

## Returns

No return value.

## Notes

Client only.

See also: GetPedInteractionPersonality
