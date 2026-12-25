---
name: CanQueueOnTheFlyRender
kind: native
category: UNKNOWN
status: experimental
confidence: verified
---

# CanQueueOnTheFlyRender

Checks that an on-demand rendering preset is active and its queue has room.

```lua
CanQueueOnTheFlyRender(): boolean
```

## Returns

Checks that an on-demand rendering preset is active and its queue has room.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(CanQueueOnTheFlyRender())
```
