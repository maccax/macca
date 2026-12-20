---
name: NetworkOverrideClockTime
kind: function
category: CLOCK
status: stable
confidence: verified
---

# NetworkOverrideClockTime

Sets the time of day for this player only, in place of the time of the server.

```lua
NetworkOverrideClockTime(hours: integer, minutes: integer, seconds?: integer): void
```

## Parameters

- `hours` (integer): 0 to 23.
- `minutes` (integer): 0 to 59.
- `seconds` (integer): 0 to 59.

## Returns

No return value.

## Notes

Client only. It stays at this time until you give another one, call NetworkClearClockTimeOverride, or the resource stops. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
NetworkOverrideClockTime(12, 0, 0)
-- later
NetworkClearClockTimeOverride()
```

See also: NetworkClearClockTimeOverride, SetClockTime
