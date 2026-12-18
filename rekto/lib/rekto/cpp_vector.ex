defmodule Rekto.CppVector do
  use Rekto.Schema

  # alias Rekto.Association.NotLoaded
  # alias Rekto.Schema.{Helpers, Metadata}
  alias Rekto.Serialization

  sanity(:array_order)

  # transform :to_byte_array

  schema do
    field(:arr_start, :u32, constraints: [non_null: true])
    field(:last_addr, :u32, constraints: [non_null: true])
    field(:arr_end, :u32)
  end

  @type t :: %__MODULE__{
          arr_start: pos_integer(),
          last_addr: pos_integer(),
          arr_end: pos_integer()
        }

  def array_order(%{arr_start: first, last_addr: last, arr_end: end_addr})
      when first < last and last <= end_addr,
      do: :ok

  def array_order(%{arr_start: first, last_addr: last}),
    do:
      {:error,
       "End address (#{Schema.Helpers.print_ptr(last)}) >= First address (#{
         Schema.Helpers.print_ptr(first)
       })"}

  @spec get_byte_size(Rekto.CppVector.t()) :: pos_integer
  def get_byte_size(%__MODULE__{arr_start: start, last_addr: last}) do
    last - start
  end

  def get_length(%__MODULE__{} = vec, type) do
    get_byte_size(vec) / Serialization.get_type_size!(type)
  end

  #
  # defp set_backing_type(%__MODULE__{backing_array: %NotLoaded{}=backing_arr}=vec, new_type) do
  #   %Rekto.CppVector{vec | backing_array: %NotLoaded{backing_arr | type: new_type}}
  # end
  # def to_byte_array(%__MODULE__{}=vec) do
  #   set_backing_type(vec, {:byte, get_byte_size(vec)})
  # end
  #
  # def set_vector_types(%{__struct__: mod, __meta__: %Rekto.Schema.Metadata{}}=o_struct) do
  #   vec_fields = Helpers.get_fields_with_opt(o_struct, :vector_type)
  #
  #   Enum.all?(vec_fields, fn {name, _, _ } ->
  #     Helpers.get_field_type!(mod, name) == __MODULE__
  #       || raise ArgumentError, "field #{name} has option :vector_type but is not a vector"
  #   end)
  #
  #   new_vec_fields =
  #     vec_fields
  #     |> Enum.map(fn {name, type, %__MODULE__{}=vec} ->
  #       {name, set_backing_type(vec, {type, get_length(vec, type)})}
  #     end)
  #
  #   struct(o_struct, new_vec_fields)
  # end

  defimpl Inspect do
    import Inspect.Algebra
    alias Rekto.Schema.Helpers

    def inspect(%Rekto.CppVector{arr_start: first, last_addr: last, arr_end: end_addr}, _) do
      concat([
        "#Rekto.CppVector<",
        "[[#{Helpers.print_ptr(first)} - #{Helpers.print_ptr(last)}] - #{
          Helpers.print_ptr(end_addr)
        }]",
        ">"
      ])
    end
  end
end
