defmodule Libkrebs.Scanner do
  @moduledoc """
  `GenServer` wrapper around [yeet engine](https://github.com/krebs-dev/yeet_engine)'s ScannerProcess.
  Reads (and scans) a foreign Windows process's memory.

  **To use the scanner, you must either add it to your supervision
  tree or manually call** `start_link/1`**.**

  ## Examples

      iex> alias Libkrebs.{Scanner, ScanPattern}
      Libkrebs.Scanner
      iex> Scanner.start_link([init_opts: [pid: 8224]])   # MEGASync on my computer
      {:ok, #PID<0.181.0>}
      iex> Scanner.scan(ScanPattern.new("MEGA"), self())
      {:ok, 579}
      iex> flush
      #Libkrebs.ScanMatch<0x03F222D0: <<77, 69, 71, 65>>>
      #Libkrebs.ScanMatch<0x056A3B78: <<77, 69, 71, 65>>>
      #Libkrebs.ScanMatch<0x06ED7220: <<77, 69, 71, 65>>>
      # 575 entries omitted...
      #Libkrebs.ScanMatch<0x3F020F80: <<77, 69, 71, 65>>>
      {:done, 579}
      :ok
  """

  @typedoc """
  Windows 32-bit userspace.
  """
  @type addr :: 0x00000000..0x7FFFFFFF

  @typedoc """
  Two types of memory can be scanned:

  * `:heap` - Writable, private memory (not just heaps, but
  also thread stacks and the like)
  * `:module` - Writable memory in the executable (vftables,
  global variables, etc.)
  """
  @type mem_type :: :heap | :module

  alias Libkrebs.ScanPattern

  @s_name __MODULE__
  @server __MODULE__.Server

  @doc """
  Spawns a new scanner with the given options.

  There can only be one scanner at a time. It is registered
  with the name of this module.

  ## Required Options

  * `:init_opts` - Options for initializing the scanner.
    * `:pid` - The Windows PID to attach to.
    * `:read_size` - Default 1 MB. How many bytes the scanner will read into a buffer at
  once.
  * `:scan_opts` - Options passed to `scan/3` by default. These can be changed by `set_scan_opts/1`.

  There are multiple buffers that are read to concurrently, so a scanner
  with a read size that is too small (less than ~256 KB) will spend a significant
  amount of time waiting on the reader mutex. It seems that, for sizes larger than
  that, Windows directly maps the desired pages into the buffer as Copy-on-Write.
  """
  def start_link(opts \\ []) do
    init_opts =
      Application.fetch_env!(:libkrebs_ex, :init_opts) |> Keyword.merge(opts[:init_opts] || [])

    scan_opts =
      Application.fetch_env!(:libkrebs_ex, :scan_opts) |> Keyword.merge(opts[:scan_opts] || [])

    server_opts = [
      init_opts: init_opts,
      scan_opts: scan_opts
    ]

    GenServer.start_link(
      @server,
      server_opts,
      name: @s_name,
      timeout: 10_000
    )
  end

  @doc """
  Creates a buffer of `num_bytes` bytes and reads to it from the given address.

  See the Rust documentation for more detail.
  """
  @spec read_n_bytes(Libkrebs.Scanner.addr(), pos_integer) :: {:ok, binary} | {:error, String.t()}
  def read_n_bytes(addr, n) do
    GenServer.call(@s_name, {:read_n_bytes, addr, n})
  end

  @doc """
  Scans the process's memory for the given pattern.

  Sends these to the given PID:

  * `t:Libkrebs.ScanMatch.t/0` structs.
  * `{:done, count}`, where `count` is the number of matches.
  * `{:error, err}`, where `err` is propagated from the underlying Rust function.

  The possible return values of this function are:

  * `{:ok, count}`, where `count` is the number of matches.
  * `{:error, err}`, where `err` is propagated from the underlying Rust function.

  ## Options

  * `:scan_type` - The `t:mem_type/0` to scan for.
  * `:print` - Whether to print performance info (from the Rust side).

  ## Examples

  ```elixir
  defmodule ProcScanner do
    # Simple accumulator process
    def save_matches(acc \\ []) do
      receive do
        %ScanMatch{} = match -> save_matches([match | acc])
        {:done, _count} -> {:ok, acc}
        {:error, _err} = t -> t
      after
        20_000 ->
          acc
      end
    end

    def get_pattern_matches(%ScanPattern{} = pattern) do
      # Task to accumulate the matches
      acc_task = Task.async(__MODULE__, :save_matches, [[]])
      %Task{pid: acc_pid} = acc_task

      Scanner.scan(pattern, acc_pid, opts)

      Task.await(acc_task, 20_000)
    end
  end
  ```
  """
  @spec scan(Libkrebs.ScanPattern.t(), pid, Keyword.t()) ::
          {:ok, pos_integer} | {:error, String.t()}
  def scan(%ScanPattern{} = pattern, recipient, opts \\ []) do
    GenServer.call(@s_name, {:scan, pattern, recipient, opts})
  end

  @doc """
  Refreshes the process' memory layout.

  Refreshing the layout allows the scanner to be aware of
  newly allocated pages, and stops it from trying to scan
  deallocated ones and filling up your logs with Windows Errors.

  The memory layout refreshes itself every minute by default, but you
  can call this function manually if you know when a big change is coming
  in advance.
  """
  @spec force_refresh() :: :ok
  def force_refresh do
    GenServer.cast(@s_name, :force_refresh)
  end

  @doc """
  Gets a C++ string (of any length) from the given address, if there is one.
  Built into the scanner due to how often it is used.

  See the Libkrebs Rust documentation for more detail.
  """
  @spec get_cpp_string(Libkrebs.Scanner.addr()) :: {:ok, String.t()} | {:error, String.t()}
  def get_cpp_string(addr) when is_integer(addr) and addr > 0 do
    GenServer.call(@s_name, {:get_cpp_string, addr})
  end

  @doc """
  Gets a C++ vector (of any length) from the given address, if there is one.
  Returns the raw binary data in the vector's backing store. This, in turn,
  can be converted to a list by Rekto's serialization functions.

  See the Libkrebs Rust documentation for more detail.
  """
  @spec get_cpp_vector(Libkrebs.Scanner.addr()) :: {:ok, binary} | {:error, String.t()}
  def get_cpp_vector(addr) when is_integer(addr) and addr > 0 do
    GenServer.call(@s_name, {:get_cpp_vector, addr})
  end

  @doc """
  Checks whether the given address is located in a section of memory with the given `t:mem_type/0`.
  """
  @spec in_memory?(Scanner.addr(), Scanner.mem_type()) :: boolean
  def in_memory?(addr, mem_type)
      when is_integer(addr) and addr >= 0 and mem_type in [:heap, :module] do
    GenServer.call(@s_name, {:in_memory, addr, mem_type})
  end

  @doc """
  Sets server-level options for `scan/3`. These override the configs specified
  in `config.exs`, and can in turn be overriden by the options
  passed to an individual `scan/3` call.

  ## Examples

      iex> Scanner.set_opts([print: true])
      :ok

  """
  @spec set_opts(Keyword.t()) :: :ok
  def set_opts(opts) do
    GenServer.cast(@s_name, {:set_opts, opts})
  end
end
