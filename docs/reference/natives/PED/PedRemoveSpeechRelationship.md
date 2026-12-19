---
name: PedRemoveSpeechRelationship
kind: native
category: PED
status: stable
confidence: strong
---

# PedRemoveSpeechRelationship

Removes a speech relationship from the ped.

```lua
PedRemoveSpeechRelationship(ped: Ped, relationshipHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `relationshipHash` (Hash): Identifier of a speech relationship definition. Observed values include partnerfreeroam (0x08B0B06A).

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
PedRemoveSpeechRelationship(PlayerPedId(), relationshipHash)
```

See also: PedApplySpeechRelationship
