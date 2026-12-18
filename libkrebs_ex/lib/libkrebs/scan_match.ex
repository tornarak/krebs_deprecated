defmodule Libkrebs.ScanMatch do
  @moduledoc """
  A series of bytes that matched a `Libkrebs.ScanPattern`.

  Consists of the bytes in question, and the address at which
  they were found.
  """

  @enforce_keys [:addr, :value]
  defstruct [:addr, :value]

  @type t :: %__MODULE__{
          addr: pos_integer,
          value: binary
        }

  defimpl Inspect do
    import Inspect.Algebra

    alias Inspect.Opts
    alias Libkrebs.ScanMatch

    defp format_addr(addr) do
      "0x#{addr |> Integer.to_string(16) |> String.pad_leading(8, "0")}"
    end

    def inspect(%ScanMatch{addr: addr, value: value}, _opts) do
      concat([
        concat(
          "#Libkrebs.ScanMatch<",
          concat(format_addr(addr), ":")
        ),
        break(" "),
        to_doc(value, %Opts{binaries: :as_binaries}),
        ">"
      ])
    end
  end
end
