defmodule Rekto.Association do
  @moduledoc false

  defmodule NotLoaded do
    @enforce_keys [:__meta__, :type]
    defstruct [:__meta__, :type]

    @derive Inspect

    @type t ::
            %__MODULE__{
              __meta__: Rekto.Schema.Metadata.t(),
              type: Rekto.Serialization.datatype()
            }

    defimpl Inspect do
      import Inspect.Algebra
      alias Rekto.Schema.Helpers

      def inspect(
            %Rekto.Association.NotLoaded{
              __meta__: %Rekto.Schema.Metadata{addr: addr},
              type: type
            },
            _
          ) do
        concat([
          "#Rekto.Association.NotLoaded<",
          "#{inspect(type)} @ #{Helpers.print_ptr(addr)}",
          ">"
        ])
      end
    end
  end

  defmodule Primitive do
    @enforce_keys [:__meta__, :type, :value]
    defstruct [:__meta__, :type, :value]

    @derive Inspect

    @type t ::
            %__MODULE__{
              __meta__: Rekto.Schema.Metadata.t(),
              type: Rekto.Serialization.primitive(),
              value: any
            }
  end

  defmodule Error do
    defstruct [:message]

    @derive Inspect

    @type t :: %__MODULE__{message: any}
  end
end
