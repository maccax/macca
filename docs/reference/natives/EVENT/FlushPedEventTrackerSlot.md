---
name: FlushPedEventTrackerSlot
kind: native
category: EVENT
status: experimental
confidence: strong
---

# FlushPedEventTrackerSlot

Clears one of the ped's four tracker histories.

```lua
FlushPedEventTrackerSlot(ped: Ped, trackerSlot: integer): void
```

## Parameters

- `ped` (Ped): Ped whose reaction, profile or event history is used.
- `trackerSlot` (integer): Tracker slot on the ped. The four slots are numbered 0 through 3.

## Returns

No return value.
