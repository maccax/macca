---
name: RotateObject
kind: native
category: OBJECT
status: experimental
confidence: verified
---

# RotateObject

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Turns the object one step toward the target heading along the shorter arc. Returns true if the current or updated heading equals the target.

```lua
RotateObject(object: Entity, targetHeading: number, headingStep: number): boolean
```

## Parameters

- `object` (Entity): World object to check.
- `targetHeading` (number): Target heading in radians, from zero inclusive to two pi exclusive.
- `headingStep` (number): Positive angular step in radians per call.

## Returns

Turns the object one step toward the target heading along the shorter arc. Returns true if the current or updated heading equals the target.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RotateObject(object, targetHeading, headingStep)
```
