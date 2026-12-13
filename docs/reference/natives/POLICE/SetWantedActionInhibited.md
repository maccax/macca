---
name: SetWantedActionInhibited
kind: native
category: POLICE
status: stable
confidence: strong
---

# SetWantedActionInhibited

Controls whether a scripted scene can trigger a wanted action.

```lua
SetWantedActionInhibited(playerPed: Ped, enabled: boolean): void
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
SetWantedActionInhibited(PlayerPedId(), true)
```

See also: SetWantedLevelForPed, SetMaxWantedLevel
