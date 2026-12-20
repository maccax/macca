---
name: GetPedArmour
kind: function
category: PED
status: stable
confidence: verified
---

# GetPedArmour

Gives the armour of a ped.

```lua
GetPedArmour(ped: Ped): integer
```

## Parameters

- `ped` (Ped): The ped.

## Returns

The armour, all zones together.

## Notes

Client only. The game counts armour by zones of the body: this is their sum. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
print(GetPedArmour(PlayerPedId()))
```

See also: GetPedTotalArmour, SetArmourZoneHealth
