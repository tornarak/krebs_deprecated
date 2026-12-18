import Config

config :rekto,
  default_ptr_type: :u32

config :libkrebs_ex,
  init_opts: [
    read_size: 1 * 1024 * 1024
  ],
  scan_opts: [
    print: false
  ]
