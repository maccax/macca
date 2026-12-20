---
name: EndTextCommandBusyspinnerOn
kind: function
category: HUD
status: stable
confidence: verified
---

# EndTextCommandBusyspinnerOn

Shows the waiting sign, at the bottom right, until BusyspinnerOff.

```lua
EndTextCommandBusyspinnerOn(type?: integer): void
```

## Parameters

- `type` (integer): Read and ignored.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
EndTextCommandBusyspinnerOn(4)
```

See also: BeginTextCommandBusyspinnerOn, BusyspinnerOff, BusyspinnerIsOn
