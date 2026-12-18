defmodule Cancex.Rblx.Services do
  alias Rekto.{ChildEntry, CppVector}
  alias Cancex.Repo
  alias Cancex.Rblx.Instance

  defmodule DataModel do
    use Rekto.Schema

    schema extends: Instance do
      field(:services, CppVector, vector_type: ChildEntry)
    end

    @spec get_services(%DataModel{services: CppVector.t()}, Keyword.t()) :: [%Instance{}]
    def get_services(%__MODULE__{services: services}, opts \\ []) do
      {:ok, service_list} = Repo.get_cpp_vector(services, ChildEntry)

      Cancex.Rblx.Helpers.get_children_from_list(service_list, Instance, opts)
    end
  end

  defmodule Players do
    use Rekto.Schema

    defmodule Player do
      use Rekto.Schema

      schema extends: Instance do
        points_to(:character, Instance, offset: 0x58)
      end
    end

    schema extends: Instance do
      points_to(:players_vector, CppVector, offset: 0xAC, vector_type: ChildEntry)
      points_to(:local_player, Player, offset: 0xC8)
    end

    @spec get_players(%Players{}, Keyword.t()) :: [%Player{}]
    def get_players(%__MODULE__{players_vector: %CppVector{} = plrs}, opts \\ []) do
      {:ok, players_list} = Repo.get_cpp_vector(plrs, ChildEntry)

      Cancex.Rblx.Helpers.get_children_from_list(players_list, Player, opts)
    end
  end
end
