# rbxlx-to-rojo (now supports .rbxl!)
Tool to convert existing Roblox games into Rojo projects by reading their `rbxl` or `rbxlx` place files.

# Using rbxlx-to-rojo
## Setup
Before you can use rbxlx-to-rojo, you need the following:

- At least Rojo 0.5.0 Alpha 12 or higher to use the tool.
- An `rbxl` or `rbxlx` place file that has scripts

Download the latest release of rbxlx-to-rojo here: https://github.com/rojo-rbx/rbxlx-to-rojo/releases
## Porting the game
Before you can port your game into Rojo projects, you need a place/model file. If you have an existing game that isn't exported:

- Go to studio, click on any place, and then click on File -> Save to file as.

- Create a folder and name it whatever you want.
### Steps to port the game:
1. Double-click on rbxlx-to-rojo on wherever you installed it.
2. Select the .rbxl file you saved earlier.
3. Now, select the folder that you just created.

The tool creates a new subdirectory named after the input file; it must not
already exist. From a source checkout, it can also be run with:

```text
cargo run --release --features cli -- "path\to\place.rbxl" "path\to\output-folder"
```

This converter cannot represent multiple siblings with the same name as
separate filesystem entries. It exports subsequent duplicates with a `__2`,
`__3`, etc. suffix and logs a warning in the project directory. Their Roblox
names will change when synced, so references to them may need manual
adjustment. Review the log and keep a backup of the original place.

If you followed the steps correctly, you should see something that looks like this:
![](assets/folders.png)

Congratulations, you successfully ported an existing game using rbxlx-to-rojo!

## License
rbxlx-to-rojo is available under The Mozilla Public License, Version 2. Details are available in [LICENSE.md](LICENSE.md).
