---
name: DoesEntityMeetScreenSizeThreshold
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# DoesEntityMeetScreenSizeThreshold

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks if projected width or height reaches the threshold. Returns false if projection fails.

```lua
DoesEntityMeetScreenSizeThreshold(entity: Entity, threshold: number): boolean
```

## Parameters

- `entity` (Entity): Entity to use.
- `threshold` (number): Minimum threshold, 0.1 observed.

## Returns

Checks if projected width or height reaches the threshold. Returns false if projection fails.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(DoesEntityMeetScreenSizeThreshold(PlayerPedId(), 1.0))
```
