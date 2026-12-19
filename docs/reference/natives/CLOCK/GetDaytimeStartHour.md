---
name: GetDaytimeStartHour
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetDaytimeStartHour

Returns the earlier of two day-phase boundaries in decimal game-clock hours. The pair is used to test whether the current time lies inside the daytime interval.

```lua
GetDaytimeStartHour(): number
```

## Returns

Time of the earlier boundary in decimal hours.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetDaytimeStartHour())
```

See also: GetDaytimeEndHour
