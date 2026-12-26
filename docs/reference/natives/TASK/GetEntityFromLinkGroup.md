---
name: GetEntityFromLinkGroup
kind: native
category: TASK
status: stable
confidence: verified
---

# GetEntityFromLinkGroup

Gets a member entity from a local link group or a null handle if unavailable.

```lua
GetEntityFromLinkGroup(linkOwner: Entity, linkedGroup: integer, linkedMember: integer): Entity
```

## Parameters

- `linkOwner` (Entity): Entity whose links are being queried or changed.
- `linkedGroup` (integer): Integer key of an existing link group.
- `linkedMember` (integer): Second key matched by equality within the group.

## Returns

The member entity of the local link group, or a null handle if unavailable.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- crate: an object of your script
print(GetEntityFromLinkGroup(crate, 0, 0))
```
