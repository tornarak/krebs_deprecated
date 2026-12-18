defmodule Mix.Tasks.Cancex.Hax do
  @shortdoc "Attaches the repo to a running process, then opens an IEx shell"

  @moduledoc ~S"""
  Starts Cancex (as well as its dependencies, Libkrebs and Rekto) and IEx, in that order.
  A PID or name is required; if a process cannot be found, the task will throw an error.

  # Example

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

  # Command-Line Options

  * `name` - Name of the process to attach to. Searching by window name
  is a bit of a crapshoot on a modern system; use `pid` instead if this option proves fruitless.
  * `pid` - PID of the process to attach to. Overrides `name`.
  """

  use Mix.Task

  @requirements ["compile"]

  @impl Mix.Task
  def run(cl_args) do
    args = parse_args(cl_args)

    proc_pid =
      args[:pid] ||
        if args[:name] do
          Libkrebs.get_pid(args[:name]) ||
            raise ArgumentError, ~s|Process "#{args[:name]}" not found|
        else
          raise ArgumentError, "Must supply --name or --pid to attach to"
        end

    Application.put_env(:cancex, :pid, proc_pid)

    Application.ensure_all_started(:cancex, :permanent)
    Application.ensure_all_started(:iex, :permanent)
    IEx.Server.run([])
  end

  defp parse_args(cl_args) do
    cl_args
    |> OptionParser.parse!(strict: [name: :string, pid: :integer])
    |> elem(0)
  end
end
