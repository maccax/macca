---
name: GetPedType
kind: function
category: PED
status: stable
confidence: verified
---

# GetPedType

Tells what kind of ped this is, with the numbers of the previous game.

```lua
GetPedType(ped: Ped): integer
```

## Parameters

- `ped` (Ped): The ped.

## Returns

2 a player, 4 a man, 5 a woman, 6 a police officer, 28 an animal.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
if GetPedType(ped) == 28 then print("an animal") end
```

See also: IsPedHuman, IsPedACop
