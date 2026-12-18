 [libkrebs](https://github.com/krebs-dev/libkrebs) extension for working with ROBLOX. 
 
 Allows you to find vftables and metadata for all entries in the data model. Does not ever intend to provide a Lua executor.
 
 # Usage
 
In order to get a grip on the DataModel, you first have to attach to a Roblox process. This can be done by instantiating an instance of `Rblx`:

```rust
 let mut rblx = Rblx::new().unwrap();
```

From here, we can fetch the DataModel. This is a prerequisite to getting any service.

```rust
// game
let r_data_model : Result<DataModel, String> = rblx_proc.get_data_model();
```

Getting a service is as easy as in RBXLua:

```rust
// game:GetService(name)
let players = data_model.get_service("Players")
			.expect("WHERE IS EVERYBODY?");
```

As is getting children and parents:

```rust
// Instance:GetChildren()
let all_stuff : Vec<Instance> = workspace.get_children()?;

// Instance:FindFirstChild(name)
// god i miss chair racing :(
let coolest_guy : Option<Instance> = workspace.find_first_child("SpeedySeat")?;

// As in scripting, an instance can have no parent when it is on the 
// top level, or is awaiting garbage collection (stupid devs leak tons of them).
let game : Option<Instance> = workspace.get_parent()?;
assert!(game.is_some());

// Due to Rust's type system and the considerable cost of "reflection",
// `Instance` is a class, not a trait; you must explicitly cast it to a
// more specific type.
let data_model = DataModel::from_instance(game.unwrap());

// You can also cast back to instance.
// This consumes the specific type.
let i_data_model = data_model.as_instance();
```

All instances returned by these functions are `RblxValue`s, effectively wrappers around the address - all the headache of smart pointers, with none of the guarantees! Because they point into structs in a foreign process's memory that can be moved or GC'ed at any moment, these "sped pointers" fetch the entire struct from memory and validate it every time they are accessed. To get a "snapshot" of an Instance's memory layout at a moment in time, use `Instance.get_value()`:

```rust
// the in-game camera
let camera = Camera::from_instance(i_workspace.find_first_child_of_class("Camera").unwrap().unwrap());

// The actual value types are prefixed with an underscore.
// This variable contains, among other things, the position and rotation of the
// camera at the time the function is called. Useful for math functions like WorldToScreen.
let cam_value: _Camera = camera.get_value()?;
```

 # Example
 
 This program attaches to a Roblox process, and outputs the raw data in the current `Camera` as well as the `Players` service.

 ```rust
fn main() -> Result<(), String> {
	let rblx = Rblx::new()
		.expect("Unable to find a Roblox Process");

	let r_data_model : Result<DataModel, String> = rblx_proc.get_data_model();

	if r_data_model.is_ok() {
		let data_model = r_data_model.unwrap();
		println!("{:08X}", data_model.addr);

		println!("datamodel {:X?}", data_model.get_value().unwrap());

		let workspace = data_model.get_service("Workspace")
			.expect("Workspace Not Found");

		let players = Players::from_instance(data_model.get_service("Players")
			.expect("Players Not Found"));
			
		// `as_instance` casts a subtype of instance to the base type.
		// It currently consumes the instance. Gonna have to work on that...
		let i_workspace = workspace.as_instance();

		let camera = Camera::from_instance(i_workspace.find_first_child_of_class("Camera").unwrap().unwrap());

		println!("players {:X?}", players.get_value()?);
		println!("camera {:X?}", camera.get_value()?);
	} else {
		println!("Error: DataModel not found");
	}

	Err(String::from("This was Epic"))
}
 ```
