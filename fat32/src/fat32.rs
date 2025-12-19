#![no_std]


pub fn run(){
    // For now, just stimulate
    list_files("/");
}

fn list_files(path: &str){
    // Replace with FAT32 logic later
    // For now we just "pretend" to list files
    dummy_print("Listing files in path: ");
    dummy_print(path);
    dummy_print("\n");
}

// A dummy print function (no_std cannot use println!)
fn dummy_print(s: &str) {
    // For now, just loop over bytes; in real kernel you write to VGA buffer or serial
    for _b in s.bytes(){
        // placeholder
    }
}

