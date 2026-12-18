defmodule Cancex.Repo do
  use Rekto.Repo

  alias Rekto.{CppVector, Query, Serialization}
  alias Libkrebs.Scanner

  @s_name __MODULE__
  @server __MODULE__.Server

  def start_link(opts) do
    #   IO.puts("senpai linked me")

    GenServer.start_link(
      @server,
      opts,
      name: @s_name,
      timeout: 10_000
    )
  end

  @impl Rekto.Repo
  def read_bytes(0, _), do: {:error, :null_ptr}

  def read_bytes(addr, n) when is_number(addr) and is_number(n) and addr > 0 and n > 0 do
    GenServer.call(@s_name, {:read_bytes, addr, n})
  end

  @impl Rekto.Repo
  def execute_query(%Query{} = q, opts \\ []) do
    GenServer.call(@s_name, {:execute_query, q, opts})
  end

  def get_cpp_string(%Rekto.CppString.Short{} = short), do: to_string(short)

  def get_cpp_string(%Rekto.CppString.Long{__meta__: %{addr: addr}}) do
    Libkrebs.Scanner.get_cpp_string(addr)
  end

  @spec get_cpp_vector(%CppVector{}, Rekto.Serialization.datatype()) ::
          {:ok, list} | {:error, :read_error | :serialization_error, String.t()}
  def get_cpp_vector(%CppVector{__meta__: %{addr: addr}} = vec, type) do
    with {:ok, c_vec_bytes} <- Scanner.get_cpp_vector(addr) do
      num_entries = div(CppVector.get_byte_size(vec), Serialization.get_type_size!(type))
      vec_type = {type, num_entries}

      with {:ok, entries} <- Serialization.from_bytes(c_vec_bytes, vec_type) do
        {:ok, entries}
      else
        {:error, serialization_err} ->
          {:error, :serialization_error, serialization_err}
      end
    else
      {:error, read_err} ->
        {:error, :read_error, read_err}
    end
  end

  def convert(%{__meta__: %{addr: addr}}, other_schema, opts \\ []) do
    get(other_schema, addr, opts)
  end
end
