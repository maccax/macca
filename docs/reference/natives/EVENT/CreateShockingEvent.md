---
name: CreateShockingEvent
kind: native
category: EVENT
status: experimental
confidence: strong
---

# CreateShockingEvent

Creates a stimulus that nearby game AI can react to.

```lua
CreateShockingEvent(descriptor: shocking event descriptor): integer
```

## Parameters

- `descriptor` (shocking event descriptor): Packed input describing the reaction stimulus. The type selector is its first word.

## Returns

Event instance identifier. Zero is returned for an unrecognized type.

## Notes

Descriptor contents depend on the stimulus.

See also: RemoveShockingEvent
