---
name: RequestWorldState
kind: native
category: STREAMING
status: stable
confidence: probable
---

# RequestWorldState

Asks for a state of the world: the game itself puts and removes everything that goes with it, such as the barriers of a race track.

```lua
RequestWorldState(owner: Hash, zone: Hash, state: Hash, priority: integer, immediate: boolean, arg6: boolean, duration: number, hours: integer): void
```

## Parameters

- `owner` (Hash): Who asks: any key of yours, always the same.
- `zone` (Hash): What the state applies to, such as a race track (0x9F4E7E44: Gellhorn).
- `state` (Hash): The state to put in place.
- `priority` (integer): The highest request wins; 2 was enough in game.
- `immediate` (boolean): true applies it without waiting for the player to be far.
- `arg6` (boolean): Unknown; false in game.
- `duration` (number): 0.0: until it is released.
- `hours` (integer): Hours of the day, 0 for all.

## Returns

No return value.

## Notes

Client only. Seen in game on 19/12/2026: the barriers of five race tracks appear and disappear, with their collision.

## Example

```lua
-- The basic loop of Gellhorn: its barriers, then back to the default state.
local me, zone = `my-races`, 0x9F4E7E44
RequestWorldState(me, zone, `basicloop`, 2, true, false, 0.0, 0)
-- later:
ReleaseWorldState(me, zone, true)
```

See also: ReleaseWorldState, GetWorldState, RequestIplHash
