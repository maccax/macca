---
name: LoadSceneStart
kind: native
category: STREAMING
status: stable
confidence: verified
---

# LoadSceneStart

Starts a directional scene streaming request and reports acceptance.

```lua
LoadSceneStart(position: vector3, direction: vector3, radius: number, loadFlags: integer): boolean
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `direction` (vector3): Second spatial vector controlling the direction of scene streaming. Its normalization is unconfirmed.
- `radius` (number): Search or effect radius in world distance units, measured from the center.
- `loadFlags` (integer): Scene streaming options. The complete set of supported flag bits is unconfirmed.

## Returns

True if the request was accepted, otherwise false.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- loads the world around a place, looking north, before a camera goes there
print(LoadSceneStart(vector3(-6723.4, 2208.4, 18.0), vector3(0.0, 1.0, 0.0), 50.0, 0))
```

See also: LoadSceneStartSphere, LoadSceneStop
