defmodule Rekto.MixProject do
  use Mix.Project

  def project do
    [
      app: :rekto,
      version: "1.1.0",
      elixir: "~> 1.10",
      start_permanent: Mix.env() == :prod,
      deps: deps(),

      # Docs
      name: "Rekto",
      source_url: "https://github.com/krebs-dev/rekto",
      homepage_url: "https://github.com/krebs-dev/rekto",
      docs: [
        # The main page in the docs
        main: "readme",
        extras: ["README.md"],
        groups_for_modules: [
          "Data Specification": [
            Rekto.Schema,
            Rekto.Schema.Constraints,
            Rekto.Schema.Helpers,
            Rekto.Schema.Metadata,
            Rekto.Placeholder
          ],
          "Data Retrieval": [
            Rekto.Repo,
            Rekto.Query,
            Rekto.Serialization,
            Rekto.Association.Error,
            Rekto.Association.NotLoaded,
            Rekto.Association.Primitive
          ],
          "Example Data": [
            Rekto.CppString,
            Rekto.CppString.Short,
            Rekto.CppString.Long
          ]
        ]
      ]
    ]
  end

  # Run "mix help compile.app" to learn about applications.
  def application do
    [
      env: [default_ptr_type: :u32],
      extra_applications: [:logger]
    ]
  end

  defp deps do
    [
      {:ex_doc, "~> 0.21", only: :dev, runtime: false}
    ]
  end
end
