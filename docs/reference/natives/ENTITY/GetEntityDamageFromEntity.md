---
name: GetEntityDamageFromEntity
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityDamageFromEntity

Adds up damage still recorded on the victim for the given source. Returns zero if there is no match.

```lua
GetEntityDamageFromEntity(victim: Entity, source: Entity): number
```

## Parameters

- `victim` (Entity): Entity whose damage history is checked.
- `source` (Entity): Entity to look up as the damage source.

## Returns

Adds up damage still recorded on the victim for the given source. Returns zero if there is no match.

## Notes

Client only. Checked in game on 21/12/2026: 25 after a hit of 25 from that entity.

## Example

```lua
-- how much damage of the player this character still carries
local function damageByMe(ped)
    return GetEntityDamageFromEntity(ped, PlayerPedId())
end
```
