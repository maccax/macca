---
name: ReleaseWorldState
kind: native
category: STREAMING
status: stable
confidence: probable
---

# ReleaseWorldState

Takes back a request for a state of the world: the default one returns by itself.

```lua
ReleaseWorldState(owner: Hash, zone: Hash, enabled: boolean): void
```

## Parameters

- `owner` (Hash): Who asks: any key of yours, always the same.
- `zone` (Hash): What the state applies to, such as a race track (0x9F4E7E44: Gellhorn).
- `enabled` (boolean): true, as the game does.

## Returns

No return value.

## Notes

Client only. Seen in game on 19/12/2026: the barriers of five race tracks appear and disappear, with their collision.

## Example

```lua
-- The basic loop of Gellhorn: its barriers, then back to the default state.
local me, zone, loop = `my-races`, 0x9F4E7E44, 0x18E380C6
RequestWorldState(me, zone, loop, 2, true, false, 0.0, 0)
-- later:
ReleaseWorldState(me, zone, true)
```

See also: RequestWorldState, GetWorldState, RequestIplHash
