defmodule Cancex do
  @moduledoc false

  use Application

  @impl true
  def start(_type, _args) do
    pid = Application.get_env(:cancex, :pid, nil)
    IO.puts("Attaching to PID #{pid}")

    Cancex.Supervisor.start_link([pid: pid], name: Cancex.Supervisor)
  end
end
