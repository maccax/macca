---
name: GetCurrentDefenseAgainstPlayersModifier
kind: native
category: PED
status: stable
confidence: strong
---

# GetCurrentDefenseAgainstPlayersModifier

Reads the defense multiplier against players, defaulting to one.

```lua
GetCurrentDefenseAgainstPlayersModifier(ped: Ped): number
```

## Parameters

- `ped` (Ped): Current ped handle.

## Returns

Reads the defense multiplier against players, defaulting to one.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCurrentDefenseAgainstPlayersModifier(PlayerPedId()))
```
