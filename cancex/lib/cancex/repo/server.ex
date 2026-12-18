defmodule Cancex.Repo.Server do
  @moduledoc false

  use GenServer

  alias Libkrebs.Scanner
  alias Cancex.Repo.Impl

  @impl GenServer
  def init(_opts) do
    {:ok, %{}}
  end

  @impl GenServer
  def handle_call({:read_bytes, addr, bytes}, _from, state) do
    {:reply, Scanner.read_n_bytes(addr, bytes), state}
  end

  @impl GenServer
  def handle_call(
        {:execute_query, query, opts},
        _from,
        state
      ) do
    {:reply, {:ok, Impl.execute_query(query, opts)}, state}
  end
end
