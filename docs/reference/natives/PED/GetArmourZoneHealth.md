---
name: GetArmourZoneHealth
kind: native
category: PED
status: stable
confidence: strong
---

# GetArmourZoneHealth

Reads the remaining armour points for a body zone. Returns -1 if unavailable.

```lua
GetArmourZoneHealth(ped: Ped, zoneIndex: integer): number
```

## Parameters

- `ped` (Ped): Ped in the world.
- `zoneIndex` (integer): Body armour zone from 0 to 5.

## Returns

The remaining armour points for the body zone, or -1 if the zone is unavailable.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetArmourZoneHealth(PlayerPedId(), 0))
```
