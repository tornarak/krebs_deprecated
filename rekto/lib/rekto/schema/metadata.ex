defmodule Rekto.Schema.Metadata do
  @enforce_keys [:addr, :assoc_type]
  defstruct [:addr, :assoc_type]

  @type t :: %__MODULE__{
          addr: non_neg_integer | nil,
          assoc_type: Rekto.Schema.assoc_type()
        }

  defimpl Inspect do
    import Inspect.Algebra
    alias Rekto.Schema.Helpers

    def inspect(%Rekto.Schema.Metadata{addr: addr, assoc_type: assoc_type}, _) do
      concat([
        "#Rekto.Schema.Metadata<",
        if addr do
          Helpers.print_ptr(addr)
        else
          "nil"
        end,
        ", ",
        inspect(assoc_type),
        ">"
      ])
    end
  end
end
