---
name: LoadSceneStart
kind: native
category: STREAMING
status: experimental
confidence: probable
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

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```

See also: LoadSceneStartSphere, LoadSceneStop
