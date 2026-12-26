---
name: StartScriptFire
kind: native
category: FIRE
status: experimental
confidence: guess
---

# StartScriptFire

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a script-managed fire at a world position.

```lua
StartScriptFire(position: vector3, fireScale: number, fireName: in<ManagedName?>, secondaryScale: number, fireFlags: uint32): integer
```

## Parameters

- `position` (vector3): World coordinates in metres, in x, y, z order.
- `fireScale` (number): Fire setting stored as a single-precision number. The physical meaning, units and normal range are not confirmed yet.
- `fireName` (in<ManagedName?>): Optional managed name hashed for the fire request. Null supplies hash zero. The resource identified by a nonempty name is not confirmed yet.
- `secondaryScale` (number): Secondary setting passed to the world fire request. Its unit and range are not confirmed yet.
- `fireFlags` (uint32): Fire behaviour mask. Zero sets no optional bits. The individual gameplay effects are not confirmed yet.

## Returns

Integer registration identifier, or 0 when registration fails. Use with a matching removal operation needs verification.

## Notes

Native contract only. A typed binding must provide the indirect argument and keep its storage alive during the call. Supplying a name requires a managed name object and an active script context.

## Example

```lua
-- StartScriptFire requires typed storage for fireName.
```

See also: GetClosestFirePos, StopFireInRange, GetNumberOfFiresInRange
