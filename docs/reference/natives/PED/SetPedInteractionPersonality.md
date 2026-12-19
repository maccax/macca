---
name: SetPedInteractionPersonality
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedInteractionPersonality(PlayerPedId(), personalityHash)
```

See also: GetPedInteractionPersonality
