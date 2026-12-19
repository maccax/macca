---
name: Unnamed_15450
kind: native
category: STREAMING
status: experimental
confidence: probable
---

# Unnamed_15450

Tells whether a zone is changing its state of the world.

```lua
Unnamed_15450(zone: Hash): boolean
```

## Parameters

- `zone` (Hash): What the state applies to, such as a race track (0x9F4E7E44: Gellhorn).

## Returns

true while a state is being put in place. Only seen false in game.

## Notes

Client only. Experimental: call it by its number. Seen in game on 19/12/2026: the barriers of five race tracks appear and disappear, with their collision.

## Example

```lua
-- The basic loop of Gellhorn: its barriers, then back to the default state.
local me, zone = `my-races`, 0x9F4E7E44
Macca.InvokeNative(15287, me, zone, 0x18E380C6, 2, true, false, Macca.Float(0.0), 0)
-- later:
Macca.InvokeNative(15155, me, zone, true)
```

See also: RequestIplHash, RemoveIplHash, IsIplActiveHash

Nobody knows its real name yet: `Unnamed_15450` is a placeholder. An idea? Open an issue.
