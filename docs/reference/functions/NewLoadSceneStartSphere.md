---
name: NewLoadSceneStartSphere
kind: function
category: STREAMING
status: stable
confidence: strong
---

# NewLoadSceneStartSphere

Loads the world in a sphere.

```lua
NewLoadSceneStartSphere(x: number, y: number, z: number, radius: number, flags?: integer): boolean
```

## Parameters

- `x` (number): X world coordinate.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate.
- `radius` (number): Radius in metres.
- `flags` (integer): 0 by default.

## Returns

true when the request is accepted.

## Notes

Client only. The function of the previous game, done with the natives of the game. Built from natives that work in game; not tried on its own.

## Example

```lua
NewLoadSceneStartSphere(0.0, 0.0, 50.0, 80.0)
```

See also: LoadSceneStartSphere, NewLoadSceneStop
