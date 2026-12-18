defmodule Cancex.Supervisor do
  @moduledoc false

  use Supervisor

  @sup __MODULE__

  def start_link(their_opts, your_opts) do
    Supervisor.start_link(@sup, their_opts, your_opts)
  end

  @impl true
  def init(pid: nil) do
    IO.warn("No PID given to attach to - Scanner and Repo will not start")

    Supervisor.init([], strategy: :rest_for_one)
  end

  @impl true
  def init(pid: pid) do
    children = [
      %{
        id: Libkrebs.Scanner,
        start: {Libkrebs.Scanner, :start_link, [[init_opts: [pid: pid]]]},
        restart: :permanent,
        shutdown: 5_000,
        type: :worker
      },
      %{
        id: Cancex.Repo,
        start: {Cancex.Repo, :start_link, [[]]},
        restart: :permanent,
        shutdown: 5_000,
        type: :worker
      }
    ]

    Supervisor.init(children, strategy: :rest_for_one)
  end
end
