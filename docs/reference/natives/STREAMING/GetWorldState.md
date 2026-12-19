---
name: GetWorldState
kind: native
category: STREAMING
status: stable
confidence: probable
---

# GetWorldState

Returns the state of the world in place in a zone.

```lua
GetWorldState(zone: Hash): Hash
```

## Parameters

- `zone` (Hash): What the state applies to, such as a race track (0x9F4E7E44: Gellhorn).

## Returns

The state in place, 0 when the zone is not loaded.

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

See also: RequestWorldState, ReleaseWorldState, RequestIplHash
