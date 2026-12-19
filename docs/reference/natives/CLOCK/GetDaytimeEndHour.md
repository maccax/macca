---
name: GetDaytimeEndHour
kind: native
category: CLOCK
status: stable
confidence: strong
---

# GetDaytimeEndHour

Returns the later of two day-phase boundaries in decimal game-clock hours. The pair is used to test whether the current time lies inside the daytime interval.

```lua
GetDaytimeEndHour(): number
```

## Returns

Time of the later boundary in decimal hours.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetDaytimeEndHour())
```

See also: GetDaytimeStartHour
