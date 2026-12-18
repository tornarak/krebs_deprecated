# Cancex

Bare-bones implementation of `Rekto.Repo`, and an attempt to replicate [kreblox](https://github.com/krebs-dev/kreblox) with said repo.

Part *tres*, the finale of my horrifying master plan. This is what peak retardation looks like.

# Mix Tasks

## hax

Starts Cancex (as well as its dependencies, Libkrebs and Rekto) and IEx, in that order.
A PID or name is required; if a process cannot be found, the task will throw an error.

### Example

```shell
$ mix cancex.hax --pid 20028
...

Interactive Elixir (1.10.2) - press Ctrl+C to exit (type h() ENTER for help)
iex> import Rekto.Query
Rekto.Query

iex> query = from Rekto.CppString.Short,
...>         where: [string_data: 'Hello' ++ List.duplicate(0x00, 11), length: 8, capacity: 15]
%Rekto.Query{
# ...
}

iex> Cancex.Repo.all(query)
...
[]

iex> Process.exit(self(), :forever_alone)
** (EXIT from #PID<0.192.0>) shell process exited with reason: :forever_alone

Interactive Elixir (1.10.2) - press Ctrl+C to exit (type h() ENTER for help)
iex>
```

### Command-Line Options

* `name` - Name of the process to attach to. Searching by window name
is a bit of a crapshoot on a modern system; use `pid` instead if this option proves fruitless.
* `pid` - PID of the process to attach to. Overrides `name`.

## strdump

Attaches to the process with the given name or PID, reads all C++ strings
with a length between 1 and 46, and dumps them to a file.

The limit is 46 due to a rather puzzling bug. I'm trying to find the root cause.

You must supply a process name or PID, as well as a file name.

```shell
$ mix cancex.strdump filename [--name WinName] [--pid 123] [--term] [--str-term] [--no-text]
```

### Example

Attaching to the process that has the PID 20028 (which is BitTorrent, on my PC, as I'm writing this) and saving two files -
`bittorrent_strings.txt`, a text document, and `bittorrent_terms.bin`, a dump in the [Erlang External Term Format](http://erlang.org/doc/apps/erts/erl_ext_dist.html).

```shell
$ mix cancex.strdump bittorrent --pid 20028 --term
```

### Command-Line Options

* `name` - Name of the process to attach to. Searching by window name
is a bit of a crapshoot on a modern system; use `pid` instead if this option proves fruitless.
* `pid` - PID of the process to attach to. Overrides `name`.
* `sep` - The separator in the dumped text document. `", "` by default.
* `term` - Whether to create a file containing the underlying Erlang term that represents
the strings - `filename_terms.bin`.
* `str-term` - Whether to create a file containing the list of strings as an Erlang term - `filename_strings.bin`.
* `no-text` - Whether *not* to create a file containing the list of strings as UTF-8 text - `filename_strings.txt`.
