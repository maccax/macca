---
name: PedApplySpeechRelationship
kind: native
category: PED
status: experimental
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

Client only.

See also: PedRemoveSpeechRelationship
