---
name: DoesEntityMeetScreenSizeThreshold
kind: native
category: ENTITY
status: stable
confidence: strong
---

# DoesEntityMeetScreenSizeThreshold

Checks if projected width or height reaches the threshold. Returns false if projection fails.

```lua
DoesEntityMeetScreenSizeThreshold(entity: Entity, threshold: number): boolean
```

## Parameters

- `entity` (Entity): Entity to use.
- `threshold` (number): Minimum threshold, 0.1 observed.

## Returns

True if projection succeeds and either projected dimension reaches the threshold.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesEntityMeetScreenSizeThreshold(PlayerPedId(), 1.0))
```
