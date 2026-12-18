defmodule Cancex.Rblx.Camera do
  use Rekto.Schema

  alias Cancex.Rblx.{CFrame, Instance}

  defmodule ScreenInfo do
    use Rekto.Schema

    schema do
      field(:fov, :f32)
      field(:width, :u16, offset: 0x08)
      field(:height, :u16)
    end
  end

  schema extends: Instance do
    field(:camera_vftable, :u32)
    field(:cframe, CFrame, offset: 0x60)
    field(:screen_info, ScreenInfo, offset: 0x1AC)
  end
end
