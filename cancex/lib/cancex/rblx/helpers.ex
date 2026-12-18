defmodule Cancex.Rblx.Helpers do
  alias Cancex.Rblx
  alias Cancex.Repo

  alias Rekto.CppString

  @spec get_children_from_list([%Rblx.ChildEntry{} | pos_integer], module, Keyword.t()) :: [
          %{__struct__: module}
        ]
  def get_children_from_list(children_entries, child_type \\ Rblx.Instance, opts \\ []) do
    children_entries
    |> Enum.map(fn
      %{addr: child_addr} -> Repo.get(child_type, child_addr, opts)
      child_addr when is_number(child_addr) -> Repo.get(child_type, child_addr, opts)
    end)
    |> Enum.filter(fn
      {:ok, _} -> true
      _ -> false
    end)
    |> Enum.map(fn {:ok, x} -> x end)
  end

  def get_name(%{name: %CppString.Short{} = name}) do
    to_string(name)
  end

  def get_name(%{name: %CppString.Long{} = name}) do
    with {:ok, name} <- Repo.get_cpp_string(name) do
      name
    else
      _ -> nil
    end
  end

  def enforce_singleton({:ok, x}), do: enforce_singleton(x)
  def enforce_singleton({:error, _} = t), do: t
  def enforce_singleton([]), do: {:error, :none_found}
  def enforce_singleton([numero_uno]), do: {:ok, numero_uno}
  def enforce_singleton([_numero_uno | _] = list), do: {:error, :multiple, list}
end
