---
name: GetNumberOfBulletsImpactedEntity
kind: native
category: MISC
status: stable
confidence: strong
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

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetNumberOfBulletsImpactedEntity(PlayerPedId(), true, true))
```
