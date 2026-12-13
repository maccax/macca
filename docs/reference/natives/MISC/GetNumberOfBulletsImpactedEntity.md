---
name: GetNumberOfBulletsImpactedEntity
kind: native
category: MISC
status: experimental
confidence: probable
---

# GetNumberOfBulletsImpactedEntity

Counts recorded bullet impacts on the entity using the selected filters.

```lua
GetNumberOfBulletsImpactedEntity(entity: Entity, playerOnly: boolean, filterB: boolean): integer
```

## Parameters

- `entity` (Entity): Live world entity whose state is queried or changed.
- `playerOnly` (boolean): Candidate ownership filter restricting the query to the player.
- `filterB` (boolean): Independent filtering switch at this position. Its selection rule is unconfirmed.

## Returns

Integer impact count under the selected filters.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
