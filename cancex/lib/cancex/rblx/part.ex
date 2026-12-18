defmodule Cancex.Rblx.Part do
  use Rekto.Schema

  alias Cancex.Rblx.{Instance, Vector3}

  defmodule PositionData do
    use Rekto.Schema

    alias Cancex.Rblx.Vector3

    schema do
      field(:position, Vector3, offset: 0x130)
    end
  end

  schema extends: Instance do
    points_to(:position_info, PositionData, offset: 0xA0)
  end
end
