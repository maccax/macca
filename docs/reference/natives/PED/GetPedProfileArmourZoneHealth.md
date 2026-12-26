---
name: GetPedProfileArmourZoneHealth
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedProfileArmourZoneHealth

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads zone points from the associated character profile. Returns -1 if the ped or component is missing.

```lua
GetPedProfileArmourZoneHealth(ped: Ped, zoneIndex: integer): number
```

## Parameters

- `ped` (Ped): Ped in the world.
- `zoneIndex` (integer): Body armour zone from 0 to 5.

## Returns

Reads zone points from the associated character profile. Returns -1 if the ped or component is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- zoneIndex: body armour zone from 0 to 5
print(GetPedProfileArmourZoneHealth(PlayerPedId(), zoneIndex))
```
