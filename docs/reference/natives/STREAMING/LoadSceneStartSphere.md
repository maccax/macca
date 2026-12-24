---
name: LoadSceneStartSphere
kind: native
category: STREAMING
status: stable
confidence: verified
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

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(LoadSceneStartSphere(GetEntityCoords(PlayerPedId()), 20.0, 0))
```

See also: LoadSceneStart, LoadSceneStop
