---
name: RotateObject
kind: native
category: OBJECT
status: stable
confidence: verified
---

# RotateObject

Turns the object one step toward the target heading along the shorter arc. Returns true if the current or updated heading equals the target.

```lua
RotateObject(object: Entity, targetHeading: number, headingStep: number): boolean
```

## Parameters

- `object` (Entity): World object to check.
- `targetHeading` (number): Target heading in degrees, from 0 to 360, 360 excluded.
- `headingStep` (number): Positive step in degrees, at each call.

## Returns

True if the heading equals the target before or after the rotation step.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- crate: an object of your script; it turns by one degree at each frame, until it faces west
while not RotateObject(crate, 90.0, 1.0) do Wait(0) end
```
