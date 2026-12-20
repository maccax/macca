---
name: NetworkClearClockTimeOverride
kind: function
category: CLOCK
status: stable
confidence: verified
---

# NetworkClearClockTimeOverride

Gives the time of the server back to the player.

```lua
NetworkClearClockTimeOverride(): void
```

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
NetworkClearClockTimeOverride()
```

See also: NetworkOverrideClockTime
