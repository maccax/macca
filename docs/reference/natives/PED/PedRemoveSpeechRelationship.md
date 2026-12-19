---
name: PedRemoveSpeechRelationship
kind: native
category: PED
status: experimental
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

Client only.

See also: PedApplySpeechRelationship
