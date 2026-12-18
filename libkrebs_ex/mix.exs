defmodule LibkrebsEx.MixProject do
  use Mix.Project

  def project do
    [
      app: :libkrebs_ex,
      compilers: [:rustler | Mix.compilers()],
      deps: deps(),
      elixir: "~> 1.10",
      rustler_crates: [krebs_ex: []],
      start_permanent: Mix.env() == :prod,
      version: "2.0.0",

      # Docs
      name: "Libkrebs",
      source_url: "https://github.com/krebs-dev/libkrebs_ex",
      homepage_url: "https://github.com/krebs-dev/libkrebs_ex",
      docs: [
        # The main page in the docs
        main: "Libkrebs",
        extras: ["README.md"]
      ]
    ]
  end

  def application do
    [
      env: env(),
      extra_applications: [:iex, :logger]
    ]
  end

  defp env do
    [
      init_opts: [
        read_size: 1 * 1024 * 1024
      ],
      scan_opts: [
        scan_type: :heap,
        print: false
      ]
    ]
  end

  # Run "mix help deps" to learn about dependencies.
  defp deps do
    [
      {:ex_doc, "~> 0.21", only: :dev, runtime: false},
      {:rustler, "0.21.0"}
    ]
  end
end
