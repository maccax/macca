---
name: GetEntityFromGlobalLinkGroup
kind: native
category: TASK
status: stable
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

The member entity of the global link group, or a null handle.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityFromGlobalLinkGroup(0, 0))
```
