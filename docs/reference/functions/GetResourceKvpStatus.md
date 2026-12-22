---
name: GetResourceKvpStatus
kind: function
category: KVP
status: stable
confidence: verified
---

# GetResourceKvpStatus

Tells whether what this resource stored is on the disk, without waiting.

```lua
GetResourceKvpStatus(): string
```

## Returns

saved: on the disk. pending: about to be written. failed: the last write failed, it is tried again. unreadable: the file of the resource cannot be read, nothing is written over it. memory: this store is kept in memory only.

## Notes

Server only.

## Example

```lua
SetResourceKvp('season:step', 'final')
while GetResourceKvpStatus() == 'pending' do Wait(50) end
print(GetResourceKvpStatus())
```

See also: SetResourceKvp
