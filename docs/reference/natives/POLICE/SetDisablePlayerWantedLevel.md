---
name: SetDisablePlayerWantedLevel
kind: native
category: POLICE
status: stable
confidence: strong
---

# SetDisablePlayerWantedLevel

Controls whether a scripted scene can trigger a wanted action.

```lua
SetDisablePlayerWantedLevel(playerPed: Ped, enabled: boolean): void
```

## Parameters

- `playerPed` (Ped): Ped controlled by the player. Obtain it with PlayerPedId().
- `enabled` (boolean): true inhibits the wanted action, false allows it.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetDisablePlayerWantedLevel(PlayerPedId(), true)
```

See also: SetWantedLevelForPed, SetMaxWantedLevel
