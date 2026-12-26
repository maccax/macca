---
name: CreateShockingEvent
kind: native
category: EVENT
status: experimental
confidence: probable
---

# CreateShockingEvent

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a stimulus that nearby game AI can react to.

```lua
CreateShockingEvent(descriptor: bytes[152]): integer
```

## Parameters

- `descriptor` (bytes[152]): Packed input describing the reaction stimulus. The type selector is its first word.

## Returns

Event instance identifier. Zero is returned for an unrecognized type.

## Notes

Descriptor contents depend on the stimulus.

See also: RemoveShockingEvent
