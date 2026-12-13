---
name: LoadSceneStartSphere
kind: native
category: STREAMING
status: experimental
confidence: probable
---

# LoadSceneStartSphere

Starts streaming a spherical scene and reports whether the request was accepted.

```lua
LoadSceneStartSphere(center: vector3, radius: number, loadFlags: integer): boolean
```

## Parameters

- `center` (vector3): World-space location as x, y and z in world distance units.
- `radius` (number): Search or effect radius in world distance units, measured from the center. Observed examples include 20.
- `loadFlags` (integer): Scene streaming options. The complete set of supported flag bits is unconfirmed. Observed examples include 1.

## Returns

True if the request was accepted, otherwise false.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```

See also: LoadSceneStart, LoadSceneStop
