---
name: GetEntitiesFromGlobalLinkGroup
kind: native
category: TASK
status: stable
confidence: strong
---

# GetEntitiesFromGlobalLinkGroup

Lists the entities of a link group shared by the whole game.

```lua
GetEntitiesFromGlobalLinkGroup(linkedGroup: integer): (boolean, table)
```

## Parameters

- `linkedGroup` (integer): Integer key of an existing link group.

## Returns

- `found` (boolean): True when the group exists.
- `list` (table): The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, linked = GetEntitiesFromGlobalLinkGroup(0)
if found then for _, entity in ipairs(linked) do print(entity) end end
```
