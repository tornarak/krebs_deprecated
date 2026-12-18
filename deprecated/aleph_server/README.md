Extracts data from a running ROBLOX process and sends it locally over HTTP for a client to display.

# Usage

* open server
* open client
* wait for server to get a hold on datamodel
* check the "show overlay" button on client

# Shell

You can also run a shell instead of the regular server process. This allows you to inspect the game's state:

```shell
aleph_server --shell
```

## Find Flags

All `find_x` commands have these flags in common:

* `--mod` - Scans the module instead of the heap
* `--print` - Prints internal performance data

## Commands List

All numbers are hexadecimal unless otherwise specified.

### find_addr

```
find_addr (addr: u32)
```

Scans for the given address (really, the given `u32`).

### find_cpp_str
```
find_cpp_str (string: str)
```

Scans for the given `std::string`.

### find_str
```
find_str (string: str)
```

Scans for the given `char*`.

### find_vec3
```
find_vec3 (x: f32, y: f32, z: f32)
```

Scans for the given `Vector3`. Float values must be exact.

### get_data_model
```
get_data_model
```

Prints the data model. All other instances can be traversed from this one.

### inspect
```
inspect (addr: u32, num_bytes: u32)
```

Prints `num_bytes` bytes at the given address.

### inspect_class
```
inspect_class (addr: u32) [--props]
```

Prints the `ClassInfo` at the given address. If the `--props` flag is supplied, lists all properties.

### inspect_inst
```
inspect_inst (addr: u32) [--children]
```

Prints the `Instance` at the given address. If the `--children` flag is supplied, lists all children.


### screen_plrs
```
screen_plrs (plrs_addr: u32, cam_addr: u32)
```

Prints the location of every player, both in world space and in the given camera's screen space. `plrs_addr` and `cam_addr` are supposed to be the addresses of the `Players` service and the desired `Camera`, respectively.
