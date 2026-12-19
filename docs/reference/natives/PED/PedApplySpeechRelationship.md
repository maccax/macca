---
name: PedApplySpeechRelationship
kind: native
category: PED
status: stable
confidence: strong
---

# PedApplySpeechRelationship

Applies a speech relationship to the ped.

```lua
PedApplySpeechRelationship(ped: Ped, relationshipHash: Hash): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `relationshipHash` (Hash): Identifier of a speech relationship definition. Observed values include partnerfreeroam (0x08B0B06A).

## Returns

Whether the requested change was accepted.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(PedApplySpeechRelationship(PlayerPedId(), relationshipHash))
```

See also: PedRemoveSpeechRelationship
