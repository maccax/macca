---
name: GetLastEntityToDamageEntity
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetLastEntityToDamageEntity

Returns the last entity to damage the victim, or an empty reference.

```lua
GetLastEntityToDamageEntity(victim: Entity): Entity
```

## Parameters

- `victim` (Entity): Entity whose damage history is checked.

## Returns

Returns the last entity to damage the victim, or an empty reference.

## Notes

Client only. Checked in game on 21/12/2026: the ped that just hurt the other one.

## Example

```lua
print(GetLastEntityToDamageEntity(PlayerPedId()))
```
