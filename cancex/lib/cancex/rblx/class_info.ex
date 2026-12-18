defmodule Cancex.Rblx.ClassInfo do
  use Rekto.Schema

  alias Rekto.{CppString, CppVector, Query}
  alias Cancex.{Rblx, Repo}

  defmodule Property do
    use Rekto.Schema

    schema do
      field(:vftable, :u32, in_module: true, constraints: [non_null: true])
      points_to(:name, CppString, constraints: [non_null: true])
      field(:name_alloc_base, :u32, constraints: [non_null: true])
      # belongs_to ClassInfo 0x18
    end
  end

  sanity(Cancex.Rblx.SanityChecks, :module_before_heap)

  transform(:offset_parent)

  schema do
    field(:vftable, :u32, in_module: true, constraints: [non_null: true])
    points_to(:name, CppString, in_heap: true, constraints: [non_null: true])
    field(:name_alloc_base, :u32)
    field(:props, CppVector, vector_type: Property, offset: 0x18)
    field(:props1, CppVector, vector_type: Property)
    # parent properties; or, parent + 0x18
    points_to(:parent, __MODULE__, offset: 0x48, in_module: true)
  end

  def offset_parent(
        %{
          parent:
            %Rekto.Association.NotLoaded{__meta__: %Rekto.Schema.Metadata{addr: addr} = meta} =
              assoc
        } = me
      ) do
    %{me | parent: %{assoc | __meta__: %{meta | addr: addr - 0x18}}}
  end

  @spec(from_name(String.t()) :: {:ok, %{__struct__: __MODULE__}}, {:error, any})
  def from_name(name) do
    name_len = String.length(name)

    unless name_len < 16, do: raise(ArgumentError, "Name must be less than 16 characters")

    name_query =
      Rekto.Query.from(CppString.Short,
        where: [
          string_data: name <> String.duplicate(<<0x00>>, 16 - name_len),
          length: name_len,
          capacity: 15
        ]
      )

    with {:ok, [_ | _] = names} <- Repo.all(name_query, scan_type: :heap, show_discarded: true) do
      addrs = Enum.map(names, &Rekto.Schema.Helpers.get_address/1)

      addrs
      |> Enum.map(fn addr ->
        Query.from(__MODULE__, where: [name: addr])
      end)
      |> Enum.map(&Repo.one(&1, scan_type: :module, show_discarded: true))
      |> Enum.filter(fn
        {:ok, _} -> true
        {:error, _} -> false
        nil -> false
      end)
      |> Enum.map(fn {_, v} -> v end)
      |> List.flatten()
      |> Rblx.Helpers.enforce_singleton()
    end
  end

  def get_props(%{} = me, opts \\ []) do
    alias Rekto.Schema.Helpers

    my_addr = Helpers.get_address(me)

    {:ok, props_bytes} =
      Libkrebs.Scanner.get_cpp_vector(my_addr + Helpers.get_field_offset!(__MODULE__, :props))

    {:ok, props1_bytes} =
      Libkrebs.Scanner.get_cpp_vector(my_addr + Helpers.get_field_offset!(__MODULE__, :props1))

    {:ok, props_list} =
      Rekto.Serialization.from_bytes(props_bytes, {:u32, div(byte_size(props_bytes), 4)})

    {:ok, props1_list} =
      Rekto.Serialization.from_bytes(props1_bytes, {:u32, div(byte_size(props1_bytes), 4)})

    Rblx.Helpers.get_children_from_list(props_list ++ props1_list, Property, opts)
  end
end
