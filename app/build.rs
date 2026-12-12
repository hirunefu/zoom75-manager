fn main() {
    // GPUI brings the manifest and shows icon 1 in its windows.
    winresource::WindowsResource::new().set_icon_with_id("icons/icon.ico", "1").set("ProductName", "ZOOM75 Manager").compile().expect("embed the icon");
}
