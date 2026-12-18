defmodule Cancex.Rblx.CFrame do
  use Rekto.Schema

  alias Cancex.Rblx.Vector3

  schema do
    field(:rotation, {{:f32, 3}, 3})
    field(:position, Vector3)
  end
end
