defmodule Libkrebs.Scanner.Impl do
  @moduledoc false

  # server internals
  # use Libkrebs.Scanner methods instead

  alias Libkrebs.Native
  alias Libkrebs.ScanPattern
  alias Libkrebs.Scanner
  alias Libkrebs.Scanner.Impl

  @type t :: %__MODULE__{
          scanner_ref: reference,
          perms: pos_integer,
          pid: pos_integer,
          name: String.t()
        }

  @derive {Inspect, only: [:pid, :name, :perms]}
  @enforce_keys [:scanner_ref, :perms, :pid]
  defstruct [:scanner_ref, :perms, :pid, :name]

  @read_size 1 * 1024 * 1024

  @default_scan_type :heap

  def create_scanner(opts) do
    pid = opts[:pid]
    read_size = opts[:read_size]

    if is_nil(pid) or is_nil(read_size),
      do:
        raise(
          ArgumentError,
          "Invalid init options: #{inspect(opts)}; :pid and :read_size required"
        )

    Impl.new(pid, read_size)
  end

  @spec new(Libkrebs.win_pid()) :: {:ok, Impl.t()} | {:error, String.t()}
  def new(win_pid, read_size \\ @read_size) when is_integer(win_pid) and is_integer(read_size) do
    Native.open_process(win_pid, read_size)
  end

  @spec refresh(Impl.t()) :: :ok | {:error, String.t()}
  def refresh(%__MODULE__{} = scanner) do
    with {:ok, {}} <- Native.refresh_layout(scanner) do
      :ok
    end
  end

  @doc """
  Closes the scanner's internal handle. You will not be able to use the
  scanner after this.

  The handle is automatically closed when the scanner is garbage collected,
  but you can never be too safe.
  """
  @spec close(Impl.t()) :: :ok | {:error, :already_closed | :windows_error}
  def close(%__MODULE__{} = scanner) do
    with {:ok, {}} <- Native.close_process(scanner) do
      :ok
    end
  end

  @spec scan(Impl.t(), ScanPattern.t(), pid, Keyword.t()) ::
          {:ok, pos_integer} | {:error, String.t()}
  def scan(%__MODULE__{} = scanner, %ScanPattern{} = pattern, recipient, opts \\ [])
      when is_pid(recipient) do
    scan_type = opts[:scan_type] || @default_scan_type
    print = opts[:print] || false

    with {:ok, scan_result} = tup <-
           Native.scan_process(scanner, ScanPattern.to_ffi(pattern), recipient, scan_type, print) do
      send(recipient, {:done, scan_result})
      tup
    else
      {:error, _err} = tup ->
        send(recipient, tup)
        tup
    end
  end

  @spec read_n_bytes(Impl.t(), Scanner.addr(), pos_integer) ::
          {:ok, binary} | {:error, String.t()}
  def read_n_bytes(%__MODULE__{} = scanner, addr, num_bytes) do
    Native.read_n_bytes(scanner, addr, num_bytes)
  end

  @spec get_cpp_string(Impl.t(), Scanner.addr()) :: {:ok, String.t()} | {:error, String.t()}
  def get_cpp_string(%__MODULE__{} = scanner, addr) do
    Native.get_cpp_string(scanner, addr)
  end

  @spec get_cpp_vector(Impl.t(), Scanner.addr()) :: {:ok, binary} | {:error, String.t()}
  def get_cpp_vector(%__MODULE__{} = scanner, addr) do
    Native.get_cpp_vector(scanner, addr)
  end

  @spec in_memory?(Impl.t(), Scanner.addr(), Scanner.mem_type()) :: boolean
  def in_memory?(%__MODULE__{} = scanner, addr, mem_type) do
    Native.is_in_memory(scanner, addr, mem_type)
  end
end
