defmodule Rekto.Query do
  @doc """
  A query for use in `c:Rekto.Repo.execute_query/1`.
  """

  @valid_opts ~w[where filter preload]a
  @enforce_keys [:schema, :where]
  defstruct [:schema | @valid_opts]

  @type t :: %Rekto.Query{
          schema: Rekto.Schema.t(),
          where: [{Rekto.Schema.field_name(), any}],
          filter: (Rekto.Schema.schema_struct() -> boolean) | nil,
          preload: [Rekto.Schema.field_name()] | nil
        }

  alias Rekto.Schema.Helpers

  defp valid_opts_set do
    MapSet.new(@valid_opts)
  end

  @spec subset(nonempty_list(), MapSet.t()) :: boolean
  defp subset([{_, _} | _] = kw, set) do
    kw
    |> Keyword.keys()
    |> MapSet.new()
    |> MapSet.subset?(set)
  end

  defp subset([_ | _] = regular_list, set) do
    regular_list
    |> MapSet.new()
    |> MapSet.subset?(set)
  end

  defp subset([], _), do: raise(ArgumentError, "bruh")

  # oh shit i independently invented changesets

  @spec enforce_non_nil(Keyword.t(), Keyword.key()) :: Keyword.t()
  defp enforce_non_nil(opts, opt_name) do
    case opts[opt_name] do
      nil ->
        raise ArgumentError, "Option #{opt_name} is required"

      [] ->
        raise ArgumentError, "Option #{opt_name} cannot be empty"

      _ ->
        opts
    end
  end

  @spec enforce_keyword(Keyword.t(), Keyword.key()) :: Keyword.t()
  defp enforce_keyword(opts, opt_name) do
    case opts[opt_name] do
      nil ->
        opts

      [{_, _} | _] ->
        opts

      _ ->
        raise ArgumentError, "Option #{opt_name} must be a non-empty keyword list"
    end
  end

  @spec enforce_subset(Keyword.t(), Keyword.key(), MapSet.t()) :: Keyword.t()
  defp enforce_subset(opts, opt_name, set) do
    opt = opts[opt_name]

    cond do
      is_nil(opt) ->
        opts

      subset(opt, set) ->
        opts

      true ->
        raise ArgumentError,
              "option #{opt_name} (#{inspect(opt)}) must be a subset of #{inspect(set)}"
    end
  end

  @doc """
  Returns a new query for the given schema and options.

  ## Required Options

  * `:where` - A non-empty keyword list of field names and values.
  For obvious reasons, only direct equivalence will result in a match.

  ## Optional Options

  * `:preload` - A list of pointer fields to preload.
  * `:filter` - A function that takes a schema struct and
  returns true or false. Effectively a dynamic sanity check.
  """
  @spec from(module, Keyword.t()) :: t
  def from(schema, opts) when is_atom(schema) do
    #   unless Schema.has_schema?(schema), do: raise(ArgumentError, "#{schema} is not a valid schema")

    unless MapSet.subset?(opts |> MapSet.new(fn {k, _} -> k end), valid_opts_set()),
      do:
        raise(
          ArgumentError,
          "The given options (#{inspect(Map.keys(opts))}) are invalid (valid options are #{
            inspect(@valid_opts)
          })"
        )

    schema_fields =
      Helpers.get_field_names(schema)
      |> MapSet.new()

    pointer_fields =
      schema_fields
      |> Enum.filter(&Helpers.field_is_pointer?(schema, &1))
      |> MapSet.new()

    unless is_list(opts[:where]),
      do: raise(ArgumentError, "Query must contain field :where, a keyword list")

    Enum.each(opts[:where], fn {name, val} ->
      type = Helpers.get_field_type!(schema, name)

      try do
        Rekto.Serialization.to_bytes(val, type)
      rescue
        _ ->
          raise ArgumentError,
                "The given value of #{name} (#{inspect(val)}) cannot be serialized as #{type}"
      end
    end)

    opts
    |> enforce_non_nil(:where)
    |> enforce_keyword(:where)
    |> enforce_subset(:where, schema_fields)
    |> enforce_subset(:preload, pointer_fields)

    unless is_nil(opts[:filter]) or is_function(opts[:filter], 1),
      do: raise(ArgumentError, "Option :filter (#{opts[:filter]}) must be a function of arity 1")

    %__MODULE__{
      schema: schema,
      where: opts[:where],
      filter: opts[:filter],
      preload: opts[:preload]
    }
  end
end
