defmodule Libkrebs.Scanner.Server do
  @moduledoc false

  use GenServer

  alias Libkrebs.ScanPattern
  alias Libkrebs.Scanner.Impl

  @impl GenServer
  def init(opts) do
    init_opts = opts[:init_opts]

    with {:ok, scanner} <- Impl.create_scanner(init_opts) do
      {
        :ok,
        %{
          scanner: scanner,
          scan_opts: opts[:scan_opts] || []
        }
      }
    end
  end

  @impl GenServer
  def handle_call({:read_n_bytes, addr, bytes}, _from, %{scanner: scanner} = state) do
    {:reply, Impl.read_n_bytes(scanner, addr, bytes), state}
  end

  @impl GenServer
  def handle_call({:get_cpp_string, addr}, _from, %{scanner: scanner} = state) do
    {:reply, Impl.get_cpp_string(scanner, addr), state}
  end

  @impl GenServer
  def handle_call({:get_cpp_vector, addr}, _from, %{scanner: scanner} = state) do
    {:reply, Impl.get_cpp_vector(scanner, addr), state}
  end

  @impl GenServer
  def handle_call(
        {:scan, %ScanPattern{} = pattern, bukkake_victim, opts},
        _from,
        %{scanner: scanner, scan_opts: server_opts} = state
      ) do
    {:reply, Impl.scan(scanner, pattern, bukkake_victim, Keyword.merge(server_opts, opts)), state}
  end

  @impl GenServer
  def handle_call(
        {:in_memory, addr, mem_type},
        _from,
        %{scanner: scanner} = state
      ) do
    {:reply, Impl.in_memory?(scanner, addr, mem_type), state}
  end

  @impl GenServer
  def handle_cast({:set_opts, new_opts}, %{scan_opts: scan_opts} = state) do
    {:noreply, %{state | scan_opts: Keyword.merge(scan_opts, new_opts)}}
  end

  @impl GenServer
  def handle_cast(:force_refresh, %{scanner: scanner} = state) do
    Impl.refresh(scanner)

    {:noreply, state}
  end

  # https://stackoverflow.com/questions/32085258/how-can-i-schedule-code-to-run-every-few-hours-in-elixir-or-phoenix-framework
  # Thanks, José!
  @impl GenServer
  def handle_info(:refresh, %{scanner: scanner} = state) do
    Impl.refresh(scanner)
    Process.send_after(self(), :refresh, 60 * 1000)

    {:noreply, state}
  end

  @impl GenServer
  def terminate(cause, %{scanner: scanner} = _state) do
    inspect(cause)

    Impl.close(scanner)
  end
end
