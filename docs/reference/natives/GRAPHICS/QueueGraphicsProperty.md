---
name: QueueGraphicsProperty
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# QueueGraphicsProperty

Queues a graphics property and its floating-point value. The queue accepts up to eight pending pairs.

```lua
QueueGraphicsProperty(propertyKey: integer, value: number): void
```

## Parameters

- `propertyKey` (integer): Key of the graphics property to queue.
- `value` (number): Floating-point value for this property.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
QueueGraphicsProperty(0, 1.0)
```
