---
name: BusyspinnerIsOn
kind: native
category: HUD
status: stable
confidence: verified
---

# BusyspinnerIsOn

Checks whether the busy indicator is active.

```lua
BusyspinnerIsOn(): boolean
```

## Returns

True if the busy indicator is active.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(BusyspinnerIsOn())
```

See also: BusyspinnerSetText, BusyspinnerOff
