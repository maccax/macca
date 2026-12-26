---
name: GetArmourZoneHealth
kind: native
category: PED
status: experimental
confidence: strong
---

# GetArmourZoneHealth

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the remaining armour points for a body zone. Returns -1 if unavailable.

```lua
GetArmourZoneHealth(ped: Ped, zoneIndex: integer): number
```

## Parameters

- `ped` (Ped): Ped in the world.
- `zoneIndex` (integer): Body armour zone from 0 to 5.

## Returns

Reads the remaining armour points for a body zone. Returns -1 if unavailable.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- zoneIndex: body armour zone from 0 to 5
print(GetArmourZoneHealth(PlayerPedId(), zoneIndex))
```
