---
name: NewLoadSceneStart
kind: function
category: STREAMING
status: stable
confidence: strong
---

# NewLoadSceneStart

Loads the world around a place, before going there.

```lua
NewLoadSceneStart(x: number, y: number, z: number, dx: number, dy: number, dz: number, radius: number, flags?: integer): boolean
```

## Parameters

- `x` (number): X world coordinate.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate.
- `dx` (number): Direction to look.
- `dy` (number): Direction to look.
- `dz` (number): Direction to look.
- `radius` (number): Radius in metres.
- `flags` (integer): 0 by default.

## Returns

true when the request is accepted.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
NewLoadSceneStart(0.0, 0.0, 50.0, 0.0, 1.0, 0.0, 100.0)
while not IsNewLoadSceneLoaded() do Wait(0) end
NewLoadSceneStop()
```

See also: LoadSceneStart, NewLoadSceneStop
