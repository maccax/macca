---
name: ReleaseObjectReference
kind: native
category: TASK
status: experimental
confidence: strong
---

# ReleaseObjectReference

Releases an object reference and clears it. The object may remain visible.

```lua
ReleaseObjectReference(object: Entity): void
```

## Parameters

- `object` (Entity): World object.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- object: world object
ReleaseObjectReference(object)
```
