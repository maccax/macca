---
name: GetEntityFromGlobalLinkGroup
kind: native
category: TASK
status: experimental
confidence: verified
---

# GetEntityFromGlobalLinkGroup

Gets a member entity from a global link group or returns a null handle.

```lua
GetEntityFromGlobalLinkGroup(linkedGroup: integer, linkedMember: integer): Entity
```

## Parameters

- `linkedGroup` (integer): Integer key of an existing link group.
- `linkedMember` (integer): Second key matched by equality within the group.

## Returns

Gets a member entity from a global link group or returns a null handle.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetEntityFromGlobalLinkGroup(linkedGroup, linkedMember)
```
