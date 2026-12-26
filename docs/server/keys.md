# Your server's keys

Your server has a key. It proves to your players that they are on your server and not on a copy of it. You never type it and they never see it.

**What to do today**: move `data/RECOVERY-KEY.txt` off the machine, and back up `data/keys` somewhere private.

## The files

| File | What it is | Where it belongs |
|---|---|---|
| `data/keys/server.key` | your server's key. Whoever has it can pass for your server | on the server, and in a private backup |
| `data/keys/succession.json` | the proof that this key is yours. Not a secret | next to it |
| `data/console.key` | the proof that you are on the machine, for the [web console](console.md). New at each start, worth nothing afterwards | on the server only |
| `data/RECOVERY-KEY.txt` | the recovery key. It alone can name a new key for your server | **anywhere but on the server**: a password manager, a USB stick |

The server creates them on its first start. While `RECOVERY-KEY.txt` is still on the machine, the console reminds you at each start: a thief would take both. Give the recovery key to nobody. Nobody from the
Macca team will ever ask for it.

If your `data` folder is in a git repository, the server writes a `.gitignore` that leaves out its keys, `secrets.cfg`, and what belongs to your players: their addresses, their names, the logs. If you already have
one, add those lines yourself: `/keys/`, `/RECOVERY-KEY*.txt`, `/secrets.cfg`, `/console.key`, `/players.db*`, `/bans.json*`, `/logs/`, `/kvp/`, `/profiles/`, `/cache/`.

## Your key was stolen, or lost

1. **Close the door first.** Change the passwords of the machine or reinstall it. Otherwise the new key will be stolen as well.
2. **On your own PC, not on the server**, open a terminal in an empty folder. If you have your server's `succession.json`, copy it there.
3. Run `macca-server --replace-key` and paste the recovery key. Two files appear: `server.key` and `succession.json`.
4. Copy **both** to `data/keys` on the server, in place of the old ones, and start it.

Players who have already been on your server get in as usual, and download its files once more. Their launcher checks that the new key was named by your recovery key. A thief who still has the old key takes
nobody with them.

If the recovery key may have been seen too, run `macca-server --replace-key --new-recovery`: you also get a new `RECOVERY-KEY.txt`, to keep in place of the old one.

## Without the recovery key

Delete nothing and start the server: it creates new keys. Everyone who has been there is told once that this is not the server of their last visit, and decides. Tell them beforehand where they usually hear from
you.

## Copying a server

- **To move it**: copy the whole folder, and run it in one place only. Two servers with the same key are one server to the launcher.
- **To make a second one**: in the copy, rename `data/keys/server.key` before the first start. The copy gets its own keys, and its own `RECOVERY-KEY.txt`.
