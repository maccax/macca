---
name: GetEntityFromScenarioPointLink
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityFromScenarioPointLink

Resolves the linked entity of an entry. The result starts as a null entity reference.

```lua
GetEntityFromScenarioPointLink(linkId: uint32): Entity
```

## Parameters

- `linkId` (uint32): Nonzero point link key.

## Returns

An entity reference, or zero for a null reference.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- linkId: the key of a point, never 0.
local entity = GetEntityFromScenarioPointLink(linkId)
if entity ~= 0 then print(GetEntityCoords(entity)) end
```
