# Sign your resources

A signature says who made a resource, and what changed in it since. Nothing is blocked by it: a resource without a signature works as before.

## You make resources

1. Give your name in the manifest, and the files that the server owner is meant to change:

```lua
-- manifest.lua
name 'my_garage'
author 'Your name'
version '1.2.0'
license 'MIT'                                   -- what you allow, in your own words
editable_files { 'config.lua', 'lang/*.json' }  -- changing them does not count as a modification
```

2. Sign the folder, with the server program, on your own PC:

```
macca-server --sign C:\my-resources\my_garage
```

It writes `creation.json` in the folder. Publish it with the rest. Sign again each time you publish: the edition goes up by one. If nothing changed, the file stays as it is.

The first time, your author key is created in `%LOCALAPPDATA%\MaccaAuthor` (`~/.local/share/macca-author` on Linux), with a recovery key in `RECOVERY-KEY.txt`. Put the recovery key somewhere else, a USB stick or
a password manager, then delete it from there. Never publish them, never put them in a resource. To sign from another PC, copy the folder there yourself.

**Your key is stolen, or your PC is lost**: run `macca-server --replace-author-key` and paste your recovery key. Then sign your resources again and publish them. The servers that know you see that it is still
you, and warn about anything the old key signs afterwards. Without your recovery key, they ask each server owner to accept you again.

## You run a server

When it starts, the console says it in one line when every signed resource is just as its author made it. Otherwise it names what is different:

| The console says | What it means |
|---|---|
| `signed by "X", changed since: 2 modified (client.lua, web/app.js)` | someone changed these files after the author signed. If it was you, all is well |
| `is now signed by someone else`, `its key is not the one of the author known here` | the resource, or its update, comes from someone else than before. Check where you took it |
| `is edition 3, older than the one already seen here` | an old version came back |
| `is no longer signed` | its signature was removed |
| `its signature is false or damaged` | the file was changed by hand, or badly copied |

- `creations` lists the authors your server knows, `creations accept <resource>` accepts the one of today.
- `macca-server --check <folder>` checks a resource you just downloaded, before you start it, and names every file that changed.

## What it does not prove

- The name is the one the author wrote. What is checked is the key: the same as yesterday, or another one.
- A signed resource is not a safe resource. It only tells you that it comes from the same person as before. You can [limit what it may do](../server/resource-rights.md).
- The line endings of a text file do not count: git changes them when it copies a repository.
