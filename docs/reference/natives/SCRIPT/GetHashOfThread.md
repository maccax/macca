---
name: GetHashOfThread
kind: native
category: SCRIPT
status: stable
confidence: verified
---

# GetHashOfThread

Returns the hash of the program running on this game script thread.

```lua
GetHashOfThread(threadId: integer): uint32
```

## Parameters

- `threadId` (integer): ID of a game script thread returned by the thread iterator.

## Returns

The hash of the program running on this game script thread.

## Notes

Client only. Zero is returned for a missing, free or exiting thread.

## Example

```lua
print(GetHashOfThread(GetIdOfThisThread()))
```

See also: ScriptThreadIteratorGetNextThreadId, GetIdOfThisThread
