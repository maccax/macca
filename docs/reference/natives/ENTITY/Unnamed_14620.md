---
name: Unnamed_14620
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# Unnamed_14620

Looks up entity data for a selector using multiple caller-owned outputs. Their full layouts remain unresolved.

```lua
Unnamed_14620(entity: Entity, selector: integer, firstOut: script buffer, secondOut: output buffer, thirdOut: script buffer): boolean
```

## Parameters

- `entity` (Entity): World entity to resolve.
- `selector` (integer): Selects a member or operation within the current context. Signed 32-bit input. Its valid application range is unresolved.
- `firstOut` (script buffer): Script storage passed by reference. The access contract is unresolved.
- `secondOut` (output buffer): Writable script-owned storage. A matching output binding is required.
- `thirdOut` (script buffer): Script storage passed by reference. The access contract is unresolved.

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_14620` is a placeholder. An idea? Open an issue.
