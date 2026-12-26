---
name: CanQueueOnTheFlyRender
kind: native
category: UNKNOWN
status: stable
confidence: verified
---

# CanQueueOnTheFlyRender

Checks that an on-demand rendering preset is active and its queue has room.

```lua
CanQueueOnTheFlyRender(): boolean
```

## Returns

True if a rendering preset is active and its queue has room.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CanQueueOnTheFlyRender())
```
