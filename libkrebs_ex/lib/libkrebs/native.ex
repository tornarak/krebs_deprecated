defmodule Libkrebs.Native do
  @moduledoc false

  alias Libkrebs.{Scanner, ScanPattern}

  # direct from NIF
  # don't use these directly, the library functions are safer and more ergonomic
  # passing something stupid to a NIF can kill the BEAM

  use Rustler, otp_app: :libkrebs_ex, crate: "krebs_ex"

  @spec new_scan_pattern(binary, binary | nil) :: ScanPattern.t()
  def new_scan_pattern(_a, _b), do: :erlang.nif_error(:nif_not_loaded)

  @spec concat_scan_patterns(ScanPattern.t(), ScanPattern.t()) :: ScanPattern.t()
  def concat_scan_patterns(_a, _b), do: :erlang.nif_error(:nif_not_loaded)

  @spec open_process(Libkrebs.win_pid(), pos_integer) :: {:ok, Impl.t()} | {:error, String.t()}
  def open_process(_a, _b), do: :erlang.nif_error(:nif_not_loaded)

  @spec refresh_layout(Impl.t()) :: {:ok, {}} | {:error, String.t()}
  def refresh_layout(_a), do: :erlang.nif_error(:nif_not_loaded)

  @spec close_process(Impl.t()) :: {:ok, {}} | {:error, :already_closed | :windows_error}
  def close_process(_a), do: :erlang.nif_error(:nif_not_loaded)

  @spec scan_process(Impl.t(), ScanPattern.t(), pid, Impl.mem_type(), boolean) ::
          {:ok, non_neg_integer} | {:error, String.t()}
  def scan_process(_a, _b, _c, _d, _e), do: :erlang.nif_error(:nif_not_loaded)

  @spec read_n_bytes(Impl.t(), Scanner.addr(), pos_integer) ::
          {:ok, String.t()} | {:error, String.t()}
  def read_n_bytes(_a, _b, _c), do: :erlang.nif_error(:nif_not_loaded)

  @spec get_cpp_string(Impl.t(), Scanner.addr()) :: {:ok, String.t()} | {:error, String.t()}
  def get_cpp_string(_a, _b), do: :erlang.nif_error(:nif_not_loaded)

  @spec get_cpp_vector(Impl.t(), Scanner.addr()) :: {:ok, binary} | {:error, String.t()}
  def get_cpp_vector(_a, _b), do: :erlang.nif_error(:nif_not_loaded)

  @spec is_in_memory(Impl.t(), Scanner.addr(), Impl.mem_type()) :: boolean
  def is_in_memory(_a, _b, _c), do: :erlang.nif_error(:nif_not_loaded)

  @spec get_pid(String.t()) :: pos_integer | nil
  def get_pid(_a), do: :erlang.nif_error(:nif_not_loaded)
end
