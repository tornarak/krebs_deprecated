defmodule Cancex.Rblx.Instance do
  use Rekto.Schema

  import Rekto.Query

  alias Rekto.{CppString, CppVector}
  alias Cancex.Rblx
  alias Cancex.Rblx.{ChildEntry, ClassInfo}
  alias Cancex.Repo

  sanity(Cancex.Rblx.SanityChecks, :module_before_heap)
  sanity(:points_to_self)

  schema do
    field(:vftable, :u32, constraints: [non_null: true], in_module: true)
    field(:this_ptr, :u32, constraints: [non_null: true], in_heap: true)
    field(:alloc_base, :u32)
    points_to(:class_info, ClassInfo, constraints: [non_null: true], in_module: true)
    points_to(:name, CppString, offset: 0x28, constraints: [non_null: true], in_heap: true)
    points_to(:children, CppVector, vector_type: ChildEntry, in_heap: true)
    points_to(:parent, __MODULE__, offset: 0x34, in_heap: true)
    field(:unk, :u8, offset: 0x47)
  end

  def points_to_self(%{__meta__: %{addr: inst_addr}, this_ptr: this}) do
    if inst_addr == this do
      :ok
    else
      {:error, "Does not contain this pointer (yes, really)"}
    end
  end

  def get_instances_of_class(%ClassInfo{__meta__: %{addr: info_addr}}) do
    Repo.all(from(__MODULE__, where: [class_info: info_addr]))
  end

  def get_singleton_of_class(%ClassInfo{__meta__: %{addr: info_addr}}) do
    Repo.one(from(__MODULE__, where: [class_info: info_addr]))
  end

  def get_parent(%{parent: %{__meta__: %{addr: addr}}}) do
    Repo.get(__MODULE__, addr)
  end

  def find_first_child(%{children: %CppVector{}} = inst, name, preload \\ nil) do
    child =
      get_children(inst)
      |> Enum.find(&(Rblx.Helpers.get_name(&1) == name))

    unless preload do
      child
    else
      Repo.preload(child, preload)
    end
  end

  def get_children(%{children: %CppVector{} = children}, opts \\ []) do
    {:ok, children_list} = Repo.get_cpp_vector(children, ChildEntry)

    Rblx.Helpers.get_children_from_list(children_list, __MODULE__, opts)
  end
end
