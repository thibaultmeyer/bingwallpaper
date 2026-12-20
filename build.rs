#[cfg(target_os = "windows")]
extern crate winres;

fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("./res/icon/gallery-256-win-icon.ico");
        res.set_language(0x0000);
        res.compile().unwrap();
    }
}
