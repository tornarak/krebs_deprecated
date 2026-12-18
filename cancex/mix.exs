defmodule Cancex.MixProject do
  use Mix.Project

  def project do
    [
      app: :cancex,
      version: "0.8.0",
      elixir: "~> 1.10",
      start_permanent: Mix.env() == :prod,
      deps: deps(),

      # Docs
      name: "Cancex",
      source_url: "https://github.com/krebs-dev/cancex",
      homepage_url: "http://github.com/krebs-dev/cancex"
    ]
  end

  # Run "mix help compile.app" to learn about applications.
  def application do
    [
      env: env(),
      extra_applications: [:iex, :logger, :rekto],
      mod: {Cancex, []}
    ]
  end

  defp env do
    []
  end

  # Run "mix help deps" to learn about dependencies.
  defp deps do
    [
      {:ex_doc, "~> 0.21", only: :dev, runtime: false},
      {:libkrebs_ex, path: "../libkrebs_ex"},
      {:rekto, path: "../rekto"}
    ]
  end
end
