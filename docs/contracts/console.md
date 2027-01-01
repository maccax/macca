# The web console of the server

For whoever changes the page or its server. To use it: [docs/server/console.md](../server/console.md).

Three programs talk: the **server**, its **watchdog** (the same program, which starts it with `--child`: `server/src/watchdog.rs`) and the
**page** (`apps/server-console`, built into `server/crates/macca-console/page`, inside the program). The watchdog holds the page: it still
answers when the server is stopped, stuck or crashed. With `--no-watchdog` there is no web console.

One JSON line per message. A message you do not know is ignored: one version may say more than the other. Times in microseconds, sizes in
bytes, rates per second, hours in milliseconds since 1970.

## The server and its watchdog

Two anonymous pipes (`server/src/panel/tubes.rs`), given to the server by `--panel <read>:<write>`: their numbers. No port, no file.

| From the server | When |
|---|---|
| `{"hello":{"name":...,"version":...,"slots":200,"port":30121,"shut":["UDP","TCP"],"newer":"0.8.1","commands":["ban",...]}}` | at the start, then when one of them changes. `newer`: a newer version of the server is out, from the signed list of versions; `null` otherwise. `shut`: what the Windows firewall closes to players on this port (`server/src/firewall.rs`); empty when it is open, or when nothing is known |
| `{"alive":{"players":143,"waiting":4}}` | every second in which the scripts' thread worked. Silent for a minute, the server is said to be stuck; five while it starts |
| `{"numbers":{"busy":0.38,"longest":13800,"sent":{"resources":...,"game":...,"files":...},"trip":45,"lost":0.002,"memory":...}}` | every second, when somebody is looking; the same measures as `/metrics` |
| `{"resources":[{"name":"garage","state":"started","mean":5120,"longest":11020,"memory":...,"sent":...,"errors":3}]}` | with `numbers`; `state`: `started`, `stopped`, or `failed` when its manifest cannot be read; `errors`: the last twenty-four hours |
| `{"happened":[{"at":...,"joined":12,"name":...,"who":"macca:..."},{"at":...,"left":12},{"at":...,"decided":"banned","who":...,"name":...,"by":...,"reason":...,"until":...}]}` | within the second in which something happened to a player, even when nobody is looking. A list that is emptied (`crates/macca-resources/src/visits.rs`), not a last state. `who` is missing for somebody who proved no identity; `decided`: `warned`, `kicked`, `banned` or `unbanned`, wherever it came from (the page, the console, the game, `DropPlayer` in the name of the resource); without `until`, for good. When the server lost some, for want of a reader for a long time, `here` gives the numbers of those who are there |
| `{"trips":[[12,45],...]}` | every five seconds, when somebody is looking: the number of each player, and their round trip in milliseconds |
| `{"why":{"resource":"garage","seconds":10,"time":[{"where":"sv.lua:212","kind":"thread","rate":50,"each":4610,"share":0.9}],"sends":[{"name":"garage:list","kind":"event","rate":12,"players":143,"bytes":...}]}}` | the `why` command is done, wherever it came from |

| From the watchdog | What it does |
|---|---|
| `{"do":"command","line":"restart garage"}` | as if typed in the window of the server, with its rights (`Console::run`, `server/src/console.rs`); with `by`, in the name of somebody and with theirs |
| `{"do":"watch","on":true}` | somebody is looking: `numbers` and `resources` start, and what each resource sends is counted |
| `{"do":"why","resource":"garage","seconds":10}` | the `why` command |
| `{"do":"warn"\|"kick"\|"ban"\|"unban","who":"macca:...","name":...,"reason":...,"hours":24}` | a decision, in fields: a reason with quotes never becomes another command. Without `hours`, for good; `who`: `#12` to kick player 12 when they have no Macca identifier, and `name` must then be theirs. With `by`, the rights of somebody: `command.warn`, `command.kick`, `command.ban`, `command.unban` |
| `{"do":"restarting","minutes":5}` | a planned restart, in 15, 5 or 1 minutes: the server tells the resources of the players who are there |
| `{"do":"door","port":40120}` | the remote door is open at this port: the server tells its players who have the `console` right |
| `{"do":"stop"}` | like `quit`. The watchdog knows whether to start it again; after twenty seconds, it cuts a server that no longer listens |

A stuck server no longer reads its pipe: a thread of its own writes there, and the watchdog never waits for it.

**The lines of the console do not go this way**: the watchdog reads them in the log (`data/logs/server-<day>.log`,
`server/src/panel/tail.rs`), where the secrets are already masked. So the page also shows what the server said before it refused a setting,
or just before a crash. A message of several lines makes one, cut at 2,000 characters.

## The watchdog and the page

`http://127.0.0.1:<console_port>`, never another address (`server/crates/macca-console`; what the page sees and asks for:
`server/src/panel/here.rs`).

- `GET /` and its files: the page, the same for everybody. It says nothing about the server, and its content policy takes no script from
  elsewhere.
- `POST /api/link` `{"machine":...}` gives `{"link":...}`: whoever can read `data/console.key` (`<port> <proof>`) is on the machine, with the
  account of the server. This file is new at each start. `macca-server --console` does this, then opens `http://127.0.0.1:<port>/#key-<link>`:
  what follows the `#` is in no request, and the page takes it out of the address.
- `POST /api/enter` `{"key":...}` gives `{"token":...}`: a link works once, for five minutes; a token lives as long as the page is open, then
  twelve hours. Both are kept in memory.
- Then, `Authorization: Bearer <token>` on everything else. **No cookie**: the one of `127.0.0.1` goes to every web program of the machine,
  whatever its port, and another site can have it sent.
- `GET /api/stream`: the news. First `{"all":{...}}`, everything the page shows; then each change: `status`, `numbers`, `resources`, `day`,
  `measuring`, `why`, `lines`, `deeds`, `trips`, and `came`, `went`, `decided` together. An empty line every ten seconds says that it is
  alive. A page that is too slow gets `all` again. `all` also has `whys`, the last measure of each resource (sixteen at most).
- `online`, in `all`, is the list of those who are there: `{"id":12,"name":...,"who":...,"since":...,"first":...,"played":...,"trip":45}`.
  `came` adds one, or completes a player who is already there; `went` gives the numbers of those who leave; `decided`, what the team decided.
- `POST /api/find`: a search, whose answer only goes to this page. `{"do":"gone","words":...}` (those who came and are no longer there) and
  `{"do":"banned","words":...}` give `{"count":...,"list":[...]}`, the 200 most recent and how many there are; `words`: a part of the name, or
  the start of the identifier. `{"do":"player","who":...}` gives `{"player":...,"banned":...,"past":[...]}`. 404: nothing answers, or the
  history is off.
- `status.can`: what this server can do besides, `online` (the players, kick them, ban them), `history`, `warn`, `announce` and `schedule`.
  **From far away, the page is the one of the launcher**: it can be older than the server, or newer. A word it does not know is shown as it
  is, a message it does not know is ignored, and a word of `can` never changes its meaning. `players` was already used by a page that had no
  server behind it (0.7.2): do not take it again.
- `POST /api/ask`: `{"do":"command","line":...}`, `{"do":"restart"|"stop"|"start"}`, `{"do":"why","resource":...}`,
  `{"do":"open_port"}`, the four decisions, as in the pipe, and `{"do":"announce","text":...}`, which is the command `announce`.
  `{"do":"schedule","hours":["06:00"]}` and `{"do":"skip"}`, with the right to restart: the watchdog does them itself, even when the server is
  stopped. 409 when it makes no sense now (stopping a stopped server, a second measure). There, the command `quit` means `stop`: the server
  stops, the page stays to start it.
- `schedule`, in `all` and then at each change: `{"hours":["06:00"],"next":...}` (`server/src/panel/schedule.rs`, kept in
  `data/console.json`).
- `open_port`: `status.asked` says where it stands. `waiting`, Windows is waiting for an approval on the screen of the machine; `consent`, it was
  not given; `ruled`, our rule is there and another one still closes the port; `other`, the reason is written in the console.
- `GET /api/report/<name>`: a crash report, by its exact name in the folder, never by a path. The server keeps the last five: 404 for an older one.
- `Host` must be `127.0.0.1:<port>` or `localhost:<port>`, or the answer is 403: a site can make its own name point at this machine. The same
  goes for `Origin`.

| What somebody did, or what happened to the server (`deeds`) | |
|---|---|
| `entry`, `command`, `restart`, `stop`, `start`, `warn`, `kick`, `ban`, `unban` | done from a page |
| `crash` | it stopped by itself, and comes back five seconds later; `report`: its report. During these five seconds, "restart" starts it at once, "stop" keeps it stopped |
| `port` | the port of the players was opened in the Windows firewall: the watchdog starts itself again as administrator, and Windows asks whoever is in front of the machine |
| `gave_up` | more than five crashes in ten minutes: it is not started again |
| `settings` | a refused setting: it did not start |
| `stuck` | silent for a minute |
| `frozen` | it no longer answered: cut and started again (`server_restartFrozen`), counted as a crash; `report`: its report. Never while it starts, nor because the machine was asleep |
| `planned` | the hour of a planned restart |
| `schedule`, `skip` | the hours changed, the next one skipped |
| `wrong_password` | somebody far away gave a wrong password; `detail`: their address |

After `gave_up` and `settings`, an open page keeps the hand: it starts the server once the cause is fixed. With no page open, the program ends
with its error code, as it does without a web console.

**Who can do what.** Nobody on the network sees the page: it only listens to this machine, except with `console_remote`. Whoever enters with the link has the rights of the
console of the machine: they can already type what they want in the window of the server. Everything done is written in
`data/logs/console-<year>-<month>.jsonl`, kept for at least thirty days, with the values of `secrets.cfg` masked as they are in the log.

## The history of the players

`data/players.db` (SQLite, `server/src/panel/book.rs`), kept by the watchdog on a thread of its own: it answers when the server is stopped,
and neither the pages nor the watchdog wait for the disk.

- `players`: the identifier `macca:...`, the last name, the first and the last visit, the time played. `past`: when, what, by whom, the
  reason, the end of a ban. **No address, nothing else.** A player without a Macca identifier is not in it.
- After a year without a visit, a player is erased with everything decided about them, unless a ban still keeps them out. This is done once a
  day. `console_playerHistory 0`: no file at all, and `history` is missing from `can`.
- The time played is written when they leave, and every ten minutes for those who are there. It stops at the last sign of life of the server:
  when it is stuck, or when the machine sleeps, nobody plays.
- While the program runs, the latest is in `players.db-wal`, beside it; when it ends, everything goes back into `players.db`. So back it up with
  the server stopped: copied one after the other while it writes, the two files may no longer fit together.
- When it cannot be read, it is set aside (`players.db.unreadable-...`) and a new one begins; written by a newer version, nobody touches it.
- **Only `data/bans.json` decides who enters.** The server writes it, the watchdog only reads it; the history tells.

## From far away, with the button of the launcher

`console_remote 1` opens the port of `console_port` in **UDP**, at the address of the server (`network_bindAddress`). Without it, nothing
listens on the network. The watchdog listens in QUIC (`macca-network`, `console.rs`), under a protocol of its own, `macca-console/1`, with the
key of the server: it reads that key once it is made, never creates it, and no message mentions it.

1. The launcher checks the key of the server, then opens a stream: `{"version":...,"name":...,"password":...,"proof":...}`. The proof of
   identity is the one of the game, under another label (`EXPORTER-Macca-console-identity`): one is worth nothing for the other. `name` is no
   longer used: a chosen name, written in the log, would pass for somebody else. The page and the log show the one under which the server saw
   them play, otherwise their identifier, shortened. `password` is optional.
2. Once in, it receives `{"version":...}`. Otherwise the connection closes: code 1, the same for a stranger, a player without the right and a
   wrong proof; code 2, the eight places are taken. Any other end is a cut, and the page tries again.
3. Then, one stream per request: a line, then its answer.

| A request | Its answer |
|---|---|
| `{"do":"stream"}` | `{"me":{"name":...,"quit":true,"commands":["kick",...]}}`, then the news of the page, the same as on the machine. `me` comes back when their rights change; an empty line says that it is alive. Without the right to look: `{"reply":"refused"}`, and nothing else |
| `{"do":"report","name":...}` | `{"report":...}`, or `null` |
| those of `POST /api/find` | `{"found":...}`, or `null`; with the right to look |
| those of `POST /api/ask` | `{"reply":"done"}`, `not_now`, `wrong` or `refused` |

**The page comes from the program of the launcher, never from the server**: `macca-net --console` (`tunnel.rs`) serves the page of the same
crate, and only lets lines of JSON through. It opens on `http://s<key>.localhost:<port>/`, one name per server: under `127.0.0.1`, two consoles
would have the same origin, and one would read the token of the other. When it is cut, the tunnel opens again when the page asks for its
stream, never for an action: it would leave long after the click. It ends with the launcher, or two minutes after the last request of a page.
The launcher asks it for the page again with a line on its input: a new link, since the old one has been used.

**Who has the right: one authority at a time.** The server, as long as it answers:
`{"do":"may","id":...,"by":{"name":...,"principals":[...],"address":...},"rights":["console",...]}` gives `{"answer":<id>,"yes":[true,...]}`. Its rights
change while it runs, and its files know nothing about it. Stopped, or silent for three seconds: its files, and only to look, stop, start,
restart and set the hours of its restarts. Those three seconds are waited for once: as long as it stays silent, the next questions leave it 300 ms.

- `console`: look. `command.quit`: stop and restart. `command.<name>`: this command, **even when a resource leaves it open to everybody**,
  because scripts give everything to a console.
- The rights are asked again every two seconds; without `console`, the stream closes, and the connection ten seconds later at most: it does not
  keep one of the eight places. One person has three of them at most. A console is served at the pace of a person: sixty requests at once, then twenty a second. Beyond that, a request closes without an answer. Somebody banned has no right left, by their identifier or by their
  address.
- The door is settled at each start of the server: `console_remote`, its address and the key of the server are read again, and it closes or
  opens again when they have changed. Never on the port of the players.
- The command and `why` leave with `by`: for a script they come from the console (`source` 0), but the engine keeps the rights of the person.
  So they never change their own (`crates/macca-resources/src/engine/afar.rs`).
- The password (`console_password`, `secrets.cfg`) adds the principal `console.password`, to which `permissions.cfg` gives what the owner of the
  server wants. Five wrong ones per address, sixty in all, in five minutes; the log gets the first one of an address and the one that
  makes it wait (`wrong_password`), for five addresses at most. It is read again at each request: once changed, the old one closes what it had
  opened. **The identity is judged first**: when it is enough, the password is not read, neither at the entry nor later. The refusal is the same for everybody, and does
  not say why.

**How the launcher knows that the console is open to them**: once the door is open (`door`), the message `__macca:tools`, sent to each player
who has the `console` right, carries its port after the byte of the F8 tools. The launcher then shows the button.
