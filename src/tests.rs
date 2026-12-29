use crate::{filesystem::FileSystem, process_instructions, structures::*};
use log::info;
use pretty_assertions::assert_eq;
use rbx_dom_weak::types::Variant;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    time::Instant,
};

#[derive(Deserialize, Serialize, Debug, PartialEq)]
enum VirtualFileContents {
    Bytes(String),
    Instance(HashMap<String, Variant>),
    Vfs(VirtualFileSystem),
}

#[derive(Deserialize, Serialize, Debug, PartialEq)]
struct VirtualFile {
    contents: VirtualFileContents,
}

#[derive(Deserialize, Serialize, Debug, Default)]
struct VirtualFileSystem {
    files: BTreeMap<String, VirtualFile>,
    tree: BTreeMap<String, TreePartition>,
    #[serde(skip)]
    finished: bool,
}

impl PartialEq<VirtualFileSystem> for VirtualFileSystem {
    fn eq(&self, rhs: &VirtualFileSystem) -> bool {
        self.files == rhs.files && self.tree == rhs.tree
    }
}

impl InstructionReader for VirtualFileSystem {
    fn finish_instructions(&mut self) {
        self.finished = true;
    }

    fn read_instruction<'a>(&mut self, instruction: Instruction<'a>) {
        match instruction {
            Instruction::AddToTree { name, partition } => {
                self.tree.insert(name, partition);
            }

            Instruction::CreateFile { filename, contents } => {
                let parent = filename
                    .parent()
                    .expect("no parent?")
                    .to_string_lossy()
                    .replace("\\", "/");
                let filename = filename
                    .file_name()
                    .expect("no filename?")
                    .to_string_lossy()
                    .replace("\\", "/");

                let system = if parent == "" {
                    self
                } else {
                    match self
                        .files
                        .get_mut(&parent)
                        .unwrap_or_else(|| panic!("no folder for {:?}", parent))
                        .contents
                    {
                        VirtualFileContents::Vfs(ref mut system) => system,
                        _ => unreachable!("attempt to parent to a file"),
                    }
                };

                let contents_string = String::from_utf8_lossy(&contents).into_owned();
                let rbxmx = filename.ends_with(".rbxmx");
                system.files.insert(
                    filename,
                    VirtualFile {
                        contents: if rbxmx {
                            let tree = rbx_xml::from_str_default(&contents_string)
                                .expect("couldn't decode encoded xml");
                            let child_id = tree.root().children()[0];
                            let child_instance = tree.get_by_ref(child_id).unwrap();
                            VirtualFileContents::Instance(
                                child_instance
                                    .properties
                                    .iter()
                                    .map(|(key, value)| (key.to_string(), value.clone()))
                                    .collect(),
                            )
                        } else {
                            VirtualFileContents::Bytes(contents_string)
                        },
                    },
                );
            }

            Instruction::CreateFolder { folder } => {
                let name = folder.to_string_lossy().replace("\\", "/");
                self.files.insert(
                    name,
                    VirtualFile {
                        contents: VirtualFileContents::Vfs(VirtualFileSystem::default()),
                    },
                );
            }
        }
    }
}

#[test]
fn run_tests() {
    let _ = env_logger::init();
    for entry in fs::read_dir("./test-files").expect("couldn't read test-files") {
        let entry = entry.unwrap();
        let path = entry.path();
        info!("testing {:?}", path);

        let mut source_path = path.clone();
        source_path.push("source.rbxmx");
        let source = fs::read_to_string(&source_path)
            .expect("couldn't read source.rbxmx")
            .replace("\r\n", "\n");

        let time = Instant::now();
        let tree = rbx_xml::from_str_default(&source).expect("couldn't deserialize source.rbxmx");
        info!(
            "decoding for {:?} took {}ms",
            path,
            Instant::now().duration_since(time).as_millis()
        );

        let mut vfs = VirtualFileSystem::default();
        let time = Instant::now();
        process_instructions(&tree, &mut vfs);
        info!(
            "processing instructions for {:?} took {}ms",
            path,
            Instant::now().duration_since(time).as_millis()
        );

        let mut expected_path = path.clone();
        expected_path.push("output.json");
        assert!(vfs.finished, "finish_instructions was not called");

        let expected = fs::read_to_string(&expected_path).expect("couldn't read output.json");
        assert_eq!(
            serde_json::from_str::<VirtualFileSystem>(&expected).unwrap(),
            vfs,
        );

        let filesystem_path = tempfile::tempdir().expect("couldn't create temporary directory");
        let mut filesystem = FileSystem::from_root(filesystem_path.path().to_path_buf());
        process_instructions(&tree, &mut filesystem);
    }
}

#[test]
fn duplicate_scripts_keep_both_sources_without_overwriting_other_names() {
    let tree = rbx_xml::from_str_default(r#"
        <roblox version="4">
          <Item class="Folder">
            <Properties><string name="Name">Folder</string></Properties>
            <Item class="ModuleScript"><Properties>
              <string name="Name">Structures</string><ProtectedString name="Source">return 1</ProtectedString>
            </Properties></Item>
            <Item class="ModuleScript"><Properties>
              <string name="Name">Structures</string><ProtectedString name="Source">return 2</ProtectedString>
            </Properties></Item>
            <Item class="ModuleScript"><Properties>
              <string name="Name">Structures__2</string><ProtectedString name="Source">return 3</ProtectedString>
            </Properties></Item>
          </Item>
        </roblox>
    "#).unwrap();
    let temp = tempfile::tempdir().unwrap();
    process_instructions(&tree, &mut FileSystem::from_root(temp.path().to_path_buf()));
    let folder = temp.path().join("src").join("Folder");
    assert_eq!(
        fs::read_to_string(folder.join("Structures.lua")).unwrap(),
        "return 1"
    );
    assert_eq!(
        fs::read_to_string(folder.join("Structures__3.lua")).unwrap(),
        "return 2"
    );
    assert_eq!(
        fs::read_to_string(folder.join("Structures__2.lua")).unwrap(),
        "return 3"
    );
}
