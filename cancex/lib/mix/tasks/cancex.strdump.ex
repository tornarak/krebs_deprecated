defmodule Mix.Tasks.Cancex.Strdump do
  @shortdoc "Dumps strings from RAM"

  @moduledoc ~S"""
  Attaches to the process with the given name or PID, reads all C++ strings
  with a length between 1 and 46, and dumps them to a file.

  The limit is 46 due to a rather puzzling bug. I'm trying to find the root cause.

  You must supply a process name or PID, as well as a file name.

  ```shell
  $ mix cancex.strdump filename [--name WinName] [--pid 123] [--term] [--str-term] [--no-text]
  ```

  # Example

  Attaching to a process with PID 20028 (which is BitTorrent, on my PC, as I'm writing this) and saving two files -
  `bittorrent_strings.txt`, a text document, and `bittorrent_terms.bin`, a dump in the [Erlang External Term Format](http://erlang.org/doc/apps/erts/erl_ext_dist.html).

  ```shell
  $ mix cancex.strdump bittorrent --pid 20028 --term
  ```

  # Command-Line Options

  * `name` - Name of the process to attach to. Searching by window name
  is a bit of a crapshoot on a modern system; use `pid` instead if this option proves fruitless.
  * `pid` - PID of the process to attach to. Overrides `name`.
  * `sep` - The separator in the dumped text document. `", "` by default.
  * `term` - Whether to create a file containing the underlying Erlang term that represents
  the strings - `filename_terms.bin`.
  * `str-term` - Whether to create a file containing the list of strings as an Erlang term - `filename_strings.bin`.
  * `no-text` - Whether *not* to create a file containing the list of strings as UTF-8 text - `filename_strings.txt`.
  """

  use Mix.Task

  alias Rekto.CppString.{Long, Short}

  @impl Mix.Task
  def run(cl_args) do
    {kwargs, args} = parse_args(cl_args)

    unless Enum.count(args) == 1, do: raise(ArgumentError, "A filename is required")
    [file_name] = args

    proc_pid = get_pid(kwargs)
    separator = kwargs[:sep] || ", "

    Application.put_env(:cancex, :pid, proc_pid)
    Application.ensure_all_started(:cancex, :permanent)

    short_string_structs =
      1..15
      |> Enum.map(fn len ->
        Rekto.Query.from(Short,
          where: [length: len, capacity: 15]
        )
      end)
      |> Enum.map(&Cancex.Repo.all/1)
      |> Enum.map(fn
        {:ok, x} -> x
        _ -> nil
      end)
      |> Enum.filter(fn x -> x end)
      |> List.flatten()

    IO.puts("Found #{length(short_string_structs)} short strings")

    long_string_structs =
      16..50
      |> Enum.map(fn len ->
        Rekto.Query.from(Long,
          where: [length: len, capacity: Long.get_capacity(len)],
          preload: [:string_buffer]
        )
      end)
      |> Enum.map(&Cancex.Repo.all/1)
      |> List.flatten()

    string_structs = short_string_structs ++ long_string_structs

    short_strings =
      short_string_structs
      |> Enum.map(&Kernel.to_string/1)

    long_strings = process_long_strings(long_string_structs)

    IO.puts("Found #{length(long_strings)} long strings")

    strings = short_strings ++ long_strings

    if kwargs[:term] do
      :ok = File.write!(file_name <> "_terms.bin", :erlang.term_to_binary(string_structs))
    end

    if kwargs[:str_term] do
      :ok = File.write!(file_name <> "_strings.bin", :erlang.term_to_binary(strings))
    end

    unless kwargs[:no_text] do
      :ok = File.write!(file_name <> "_strings.txt", Enum.join(strings, separator))
    end
  end

  @options [
    name: :string,
    pid: :integer,
    sep: :string,
    term: :boolean,
    str_term: :boolean,
    no_text: :boolean
  ]

  defp process_long_strings(long_list) do
    long_list
    |> Enum.filter(fn
      %Long{string_buffer: %Rekto.Association.Primitive{}} ->
        true

      _ ->
        false
    end)
    |> Enum.map(fn %Long{} = long ->
      # some strings are interspersed with nulls
      # let's get rid of that
      long
      |> to_charlist()
      |> Enum.filter(fn
        0 -> false
        _ -> true
      end)
      |> :erlang.list_to_binary()
    end)
  end

  defp parse_args(cl_args) do
    cl_args
    |> OptionParser.parse!(strict: @options)
  end

  defp get_pid(args) do
    args[:pid] ||
      if args[:name] do
        Libkrebs.get_pid(args[:name]) ||
          raise ArgumentError, ~s|Process "#{args[:name]}" not found|
      else
        raise ArgumentError, "Must supply --name or --pid to attach to"
      end
  end
end
