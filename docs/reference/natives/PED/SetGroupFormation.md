---
name: SetGroupFormation
kind: native
category: PED
status: stable
confidence: strong
---

# SetGroupFormation

Selects the group's formation if the formation identifier resolves.

```lua
SetGroupFormation(group: Group, formationId: integer): void
```

## Parameters

- `group` (Group): Script group handle from CreateGroup or GetPedGroupIndex.
- `formationId` (integer): How the group walks, by its number: [numbers.md](../../numbers.md) has them, for example 0 (loose).

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local group = GetPedGroupIndex(PlayerPedId())
SetGroupFormation(group, 0)
```

See also: GetGroupFormation, SetFormationAutoAssignPosition, IsPedGroupLeader, GetPedAsGroupMember
