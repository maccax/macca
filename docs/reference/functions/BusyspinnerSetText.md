---
name: BusyspinnerSetText
kind: function
category: HUD
status: stable
confidence: verified
---

# BusyspinnerSetText

Turns the waiting sign of the game on, with this text.

```lua
BusyspinnerSetText(text: string): boolean
```

## Parameters

- `text` (string): What is being waited for, 127 bytes at most.

## Returns

true when the game took it.

## Notes

Client only. At the bottom right, until BusyspinnerOff, or until the resource stops. Seen in game on 20/12/2026.

## Example

```lua
BusyspinnerSetText('Loading the garage')
Wait(2000)
BusyspinnerOff()
```

See also: BusyspinnerOff, BusyspinnerIsOn
