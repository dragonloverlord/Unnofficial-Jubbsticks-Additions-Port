#![feature(proc_macro_hygiene)]

use skyline::patching::Patch;

#[skyline::main(name = "BananasMod")]
pub fn main() {
    println!("[UJAP ACNH V3.0.3] - Begin Applying Banana Tree Patches!");

    Patch::in_text(0x113B45C).data(0xAA1303E0u32).unwrap();
    Patch::in_text(0x113B460).data(0x94550899u32).unwrap();
    Patch::in_text(0x113B464).data(0xB40000F4u32).unwrap();
    Patch::in_text(0x113B468).data(0x7123C01Fu32).unwrap();
    Patch::in_text(0x113B46C).data(0x52813B48u32).unwrap();
    Patch::in_text(0x113B470).data(0x7A481004u32).unwrap();
    Patch::in_text(0x113B474).data(0x52800048u32).unwrap();
    Patch::in_text(0x113B478).data(0x1A880508u32).unwrap();
    Patch::in_text(0x113B47C).data(0xB9000288u32).unwrap();

    println!("[UJAP ACNH V3.0.3] - Finished Applying Banana Tree Patches!");
}
