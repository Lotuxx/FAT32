#![no_std] // don't link the Rust standard library
#![no_main] // disable all Rust-level entry points

use core::panic::PanicInfo;




// ------------- Panic Handler -----------------
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop{}
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_eh_personality() {}




// ----------------- Entry point -----------------
#[unsafe(no_mangle)] // don't mangle the name of this function
//this function is the entry point, since the linker looks for a function
// named `_start` by default
pub extern "C" fn _start() -> ! {
    // Initialize file system
    let mut fs = FileSystem::new();

    // List root directory
    fs.list_files();

    // Read a file
    let content = fs.read_file("/hello.txt");
    // Normally we cannot print in no_std, so just simulate read
    let _ = content;

    // Change directory
    fs.change_directory("folder1");
    fs.list_files();

    
    loop {}
}


// --------------- File system simulation ---------------
struct FileSystem {
    current_dir: &'static str,
}

impl FileSystem {
    fn new() -> Self {
        FileSystem{
            current_dir: "/",
        }
    }


    fn list_files(&self){
        let files = match self.current_dir{
            "/" => &["hello.txt", "readme.md", "folder1"][..],
            "/folder1" => &["file1.txt", "file2.txt"][..],
            _ => &[][..],
        };
        // simulate "listing" by doing nothing (no std can't print)
        let _ = files;
    }


    fn read_file(&self, path: &str) -> &'static [u8]{
        match path{
            "/hello.txt" => b"Hello, FAT32!",
            "/readme.md" => b"This is a readme file.",
            "/folder1/file1.txt" => b"File 1 content",
            "/folder1/file2.txt" => b"File 2 content",
            _ => b""
        }
    }


    fn change_directory(&mut self, dir: &str){
        self.current_dir = match (self.current_dir, dir){
            ("/", "folder1") => "/folder1",
            ("/folder1", "..") => "/",
            _ => self.current_dir,
        }
    }
}



/*
“Because the project is no_std and links without libc, I had to provide minimal
implementations of required low-level memory functions like memcmp.”
*/

#[unsafe(no_mangle)]
pub extern "C" fn memcmp(a: *const u8, b: *const u8, len: usize) -> i32 {
    let mut i = 0;
    unsafe {
        while i < len {
            let va = *a.add(i);
            let vb = *b.add(i);
            if va != vb {
                return va as i32 - vb as i32;
            }
            i += 1;
        }
    }
    0
}
