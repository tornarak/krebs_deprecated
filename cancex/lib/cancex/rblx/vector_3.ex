defmodule Cancex.Rblx.Vector3 do
  use Rekto.Schema

  schema do
    field(:x, :f32)
    field(:y, :f32)
    field(:z, :f32)
  end
end
