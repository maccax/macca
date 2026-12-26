---
name: GetEntitiesFromLinkGroup
kind: native
category: TASK
status: experimental
confidence: strong
---

# GetEntitiesFromLinkGroup

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Fills a managed list with entities in the local group. Eligible links may outnumber copied handles.

```lua
GetEntitiesFromLinkGroup(linkOwner: Entity, linkedGroup: integer, linksOut: int64): (boolean, int64)
```

## Parameters

- `linkOwner` (Entity): Entity whose links are being queried or changed.
- `linkedGroup` (integer): Integer key of an existing link group.
- `linksOut` (int64): Address of an initialized managed list reference. The engine can replace the list.

## Returns

- `result` (boolean): Fills a managed list with entities in the local group. Eligible links may outnumber copied handles.
- `linksOut` (int64): Address of an initialized managed list reference. The engine can replace the list.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetEntitiesFromLinkGroup(linkOwner, linkedGroup, linksOut)
```
