defmodule CppVecTest do
  use ExUnit.Case

  alias Rekto.CppVector

  defmodule VectorHaver do
    use Rekto.Schema

    transform(CppVector, :set_vector_types)

    schema do
      field(:ints, CppVector, vector_type: :u32)
    end
  end
end
