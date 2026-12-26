---
name: IsPlayerWantedAndOutOfSight
kind: native
category: LAW
status: experimental
confidence: probable
---

# IsPlayerWantedAndOutOfSight

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Appears to indicate an active search after contact with the player is lost.

```lua
IsPlayerWantedAndOutOfSight(playerPed: Ped): boolean
```

## Parameters

- `playerPed` (Ped): Local player ped.

## Returns

Appears to indicate an active search after contact with the player is lost.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsPlayerWantedAndOutOfSight(PlayerPedId()))
```
