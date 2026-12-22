---
name: GetEntitiesFromGlobalLinkGroup
kind: native
category: TASK
status: experimental
confidence: strong
---

# GetEntitiesFromGlobalLinkGroup

Fills a managed list with entities from a global group. Tries a second directory if the first lookup fails.

```lua
GetEntitiesFromGlobalLinkGroup(linkedGroup: integer, linksOut: int64): (boolean, int64)
```

## Parameters

- `linkedGroup` (integer): Integer key of an existing link group.
- `linksOut` (int64): Address of an initialized managed list reference. The engine can replace the list.

## Returns

- `result` (boolean): Fills a managed list with entities from a global group. Tries a second directory if the first lookup fails.
- `linksOut` (int64): Address of an initialized managed list reference. The engine can replace the list.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetEntitiesFromGlobalLinkGroup(linkedGroup, linksOut)
```
