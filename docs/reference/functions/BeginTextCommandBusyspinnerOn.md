---
name: BeginTextCommandBusyspinnerOn
kind: function
category: HUD
status: stable
confidence: verified
---

# BeginTextCommandBusyspinnerOn

Starts the text of a waiting sign.

```lua
BeginTextCommandBusyspinnerOn(label: string): void
```

## Parameters

- `label` (string): STRING, a name given to AddTextEntry, or a label of the game.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
BeginTextCommandBusyspinnerOn('STRING')
AddTextComponentSubstringPlayerName('Saving')
EndTextCommandBusyspinnerOn(4)
-- later
BusyspinnerOff()
```

See also: EndTextCommandBusyspinnerOn, BusyspinnerOff
