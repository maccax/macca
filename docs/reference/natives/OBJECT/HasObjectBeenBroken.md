---
name: HasObjectBeenBroken
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# HasObjectBeenBroken

Tests whether the object is broken under the selected test.

```lua
HasObjectBeenBroken(object: Object, extendedCheck: boolean): boolean
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `extendedCheck` (boolean): True includes an additional object state in the broken test. False checks the primary broken flag. Observed values (1, 0).

## Returns

True if the object is broken under the selected test.

## Notes

Client only.
