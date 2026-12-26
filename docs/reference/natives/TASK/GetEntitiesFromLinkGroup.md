---
name: GetEntitiesFromLinkGroup
kind: native
category: TASK
status: stable
confidence: strong
---

# GetEntitiesFromLinkGroup

Lists the entities linked to this one in a group.

```lua
GetEntitiesFromLinkGroup(linkOwner: Entity, linkedGroup: integer): (boolean, table)
```

## Parameters

- `linkOwner` (Entity): Entity whose links are being queried or changed.
- `linkedGroup` (integer): Integer key of an existing link group.

## Returns

- `found` (boolean): True when the group exists for this entity.
- `list` (table): The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- crate: an object of your script
local found, linked = GetEntitiesFromLinkGroup(crate, 0)
if found then for _, entity in ipairs(linked) do print(entity) end end
```
