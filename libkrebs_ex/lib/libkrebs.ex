defmodule Libkrebs do
  @moduledoc """
  Elixir wrapper for parts of [libkrebs](https://github.com/krebs-dev/libkrebs) and
  [yeet engine](https://github.com/krebs-dev/yeet_engine).

  ## Configuration

  You can configure the parameters passed to `Libkrebs.Scanner.start_link/1` in your project's
  `config/config.exs` file. See that function's documentation for more details.

  ```elixir
  import Config

  config :libkrebs_ex,
    init_opts: [
      read_size: 512 * 1024
    ],
    scan_opts: [
      scan_type: :heap,
      print: true
    ]
  ```
  """

  alias Libkrebs.Native

  @typedoc """
  A Windows Process ID.

  I thought the max PID was 32,767 like in Linux, but it can
  actually be any 32-bit number on systems with serious handle leak.

  ... I'm not implying that this library leaks handles, although RAII and
  garbage-collected languages don't necessarily play nice with each other.
  """
  @type win_pid :: 0x00000001..0xFFFFFFFF

  @doc """
  Gets the PID of the process with the given name.

  Windows is usually inconsistent as hell as to whether the name maps to a PID.
  Don't rely on this.
  """
  @spec get_pid(String.t()) :: win_pid | nil
  def get_pid(name) when is_binary(name), do: Native.get_pid(name)
end
