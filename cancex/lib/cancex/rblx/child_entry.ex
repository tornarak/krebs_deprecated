defmodule Cancex.Rblx.ChildEntry do
  use Rekto.Schema

  schema do
    field(:addr, :u32)
    field(:base, :u32)
  end
end
