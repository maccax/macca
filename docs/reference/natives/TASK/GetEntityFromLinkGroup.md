---
name: GetEntityFromLinkGroup
kind: native
category: TASK
status: experimental
confidence: verified
---

# GetEntityFromLinkGroup

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Gets a member entity from a local link group or a null handle if unavailable.

```lua
GetEntityFromLinkGroup(linkOwner: Entity, linkedGroup: integer, linkedMember: integer): Entity
```

## Parameters

- `linkOwner` (Entity): Entity whose links are being queried or changed.
- `linkedGroup` (integer): Integer key of an existing link group.
- `linkedMember` (integer): Second key matched by equality within the group.

## Returns

Gets a member entity from a local link group or a null handle if unavailable.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetEntityFromLinkGroup(linkOwner, linkedGroup, linkedMember)
```
