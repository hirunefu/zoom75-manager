//! Protocols spoken by the Meletrix ZOOM75 Wireless.
//!
//! The keyboard has two independent links. USB raw HID carries VIA commands and the live values shown
//! on the screen module. The screen module itself is a Bluetooth peripheral that takes images.
pub mod ble;
pub mod ble_frame;
pub mod dial;
pub mod macros;
pub mod screen;
pub mod sim;
pub mod usb;
pub mod via;
