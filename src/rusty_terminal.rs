use windows_sys::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows_sys::Win32::Globalization::CP_UTF8;
use windows_sys::Win32::System::Console::{
    GetConsoleWindow, GetConsoleMode, GetStdHandle, SetConsoleMode, SetConsoleOutputCP,
    CONSOLE_CURSOR_INFO, SetConsoleCursorInfo, ENABLE_VIRTUAL_TERMINAL_PROCESSING, STD_OUTPUT_HANDLE,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    LoadIconW, SendMessageW, 
    HICON, ICON_BIG, ICON_SMALL, WM_SETICON,
};

use std::collections::HashMap;

pub static B4: i32 = 4;
pub static B8: i32 = 8;
pub static B16: i32 = 16;
pub static B32: i32 = 32;
pub static B64: i32 = 64;
pub static B128: i32 = 128;
pub static B256: i32 = 256;
pub static B512: i32 = 512;

pub static KB: i32 = 1024;
pub static KB2: i32 = KB*2;
pub static KB4: i32 = KB*4;
pub static KB8: i32 = KB*8;
pub static KB16: i32 = KB*16;
pub static KB32: i32 = KB*32;
pub static KB64: i32 = KB*64;
pub static KB128: i32 = KB*128;
pub static KB256: i32 = KB*256;
pub static KB512: i32 = KB*512;

pub static MB: i32 = KB*1024;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const BLACK: Self = Self { r: 0, g: 0, b: 0, a: 255 };
    pub const WHITE: Self = Self { r: 255, g: 255, b: 255, a: 255 };
    pub const GRAY: Self = Self { r: 127, g: 127, b: 127, a: 255 };
    pub const SILVER: Self = Self { r: 191, g: 191, b: 191, a: 255 };
    pub const RED: Self = Self { r: 255, g: 0, b: 0, a: 255 };
    pub const MAROON: Self = Self { r: 128, g: 0, b: 0, a: 255 };
    pub const YELLOW: Self = Self { r: 255, g: 255, b: 0, a: 255 };
    pub const OLIVE: Self = Self { r: 127, g: 127, b: 0, a: 255 };
    pub const LIME: Self = Self { r: 0, g: 255, b: 0, a: 255 };
    pub const GREEN: Self = Self { r: 0, g: 127, b: 0, a: 255 };
    pub const AQUA: Self = Self { r: 0, g: 255, b: 255, a: 255 };
    pub const TEAL: Self = Self { r: 0, g: 127, b: 127, a: 255 };
    pub const BLUE: Self = Self { r: 0, g: 0, b: 255, a: 255 };
    pub const NAVY: Self = Self { r: 0, g: 0, b: 127, a: 255 };
    pub const MAGENTA: Self = Self { r: 255, g: 0, b: 255, a: 255 };
    pub const PURPLE: Self = Self { r: 127, g: 0, b: 127, a: 255 };

    pub fn evaluate_alpha(color: Self, background: Self) -> Self {
        if color.a == 255 { color }
        else if color.a == 0 { background }
        else {
            let a = color.a as i32;
            Self { 
                r: ((color.r as i32 * a + background.r as i32 * (255 - a)) / 255).clamp(0, 255) as u8,
                g: ((color.g as i32 * a + background.g as i32 * (255 - a)) / 255).clamp(0, 255) as u8, 
                b: ((color.b as i32 * a + background.b as i32 * (255 - a)) / 255).clamp(0, 255) as u8, 
                a: 255
            }
        }
    }

    pub fn blend_colors(color1: Self, color2: Self, lerp: f32) -> Self {
        let t = lerp.clamp(0.0, 1.0);
        Self { 
            r: (color1.r as f32 * (1.0 - t) + color2.r as f32 * t) as u8, 
            g: (color1.g as f32 * (1.0 - t) + color2.g as f32 * t) as u8, 
            b: (color1.b as f32 * (1.0 - t) + color2.b as f32 * t) as u8, 
            a: (color1.a as f32 * (1.0 - t) + color2.a as f32 * t) as u8
        }
    }

    pub fn compare_colors_rgba(color1: Self, color2: Self) -> bool {
        color1.r == color2.r && color1.g == color2.g && color1.b == color2.b && color1.a == color2.a
    }

    pub fn compare_colors_rgb(color1: Self, color2: Self) -> bool {
        color1.r == color2.r && color1.g == color2.g && color1.b == color2.b
    }

    pub fn from_hex(value: u32) -> Self {
        Self { 
            r: ((value >> 24) & 0xFF) as u8, 
            g: ((value >> 16) & 0xFF) as u8, 
            b: ((value >> 8 ) & 0xFF) as u8, 
            a: ((value >> 0 ) & 0xFF) as u8 
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Vector2 {
    pub x: f64,
    pub y: f64
}

impl Vector2 {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub const ZERO: Self = Self::new(0.0, 0.0);

    pub fn compare_vector2(self, vec: Self) -> bool {
        self.x == vec.x && self.y == vec.y
    }

    pub fn length(self) -> f64 {
        self.x.hypot(self.y)
    }

    pub fn get_distance(self, end: Self) -> f64 {
        Self::length(Self::new(end.x - self.x, end.y - self.y))
    }

    pub fn add(self, vec: Self) -> Self {
        Self { x: self.x + vec.x, y: self.y + vec.y }
    }

    pub fn subtract(self, vec: Self) -> Self {
        Self { x: self.x - vec.x, y: self.y - vec.y }
    }

    pub fn multiply_scalar(self, scalar: f64) -> Self {
        Self { x: self.x*scalar, y: self.y*scalar }
    }

    pub fn divide_scalar(self, scalar: f64) -> Self {
        Self { x: self.x/scalar, y: self.y/scalar }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Vector3 {
    pub x: f64,
    pub y: f64,
    pub z: f64
}

impl Vector3 {
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);

    pub fn compare_vector3(self, vec: Self) -> bool {
        self.x == vec.x && self.y == vec.y && self.z == vec.z
    }

    pub fn length(self) -> f64 {
        (self.x.powi(2) + self.y.powi(2) + self.z.powi(2)).sqrt()
    }

    pub fn get_distance(self, end: Self) -> f64 {
        Self::length(Self::new(end.x - self.x, end.y - self.y, end.z - self.z))
    }

    pub fn add(self, vec: Self) -> Self {
        Self { x: self.x + vec.x, y: self.y + vec.y, z: self.z + vec.z }
    }

    pub fn subtract(self, vec: Self) -> Self {
        Self { x: self.x - vec.x, y: self.y - vec.y, z: self.z - vec.z }
    }

    pub fn multiply_scalar(self, scalar: f64) -> Self {
        Self { x: self.x*scalar, y: self.y*scalar, z: self.z*scalar }
    }

    pub fn divide_scalar(self, scalar: f64) -> Self {
        Self { x: self.x/scalar, y: self.y/scalar, z: self.z/scalar }
    }
}

pub struct InputState {
    current_keys: HashMap<Key, bool>,
    previous_keys: HashMap<Key, bool>,
}

#[derive(Hash, Eq, PartialEq, Clone, Copy, Debug)]
pub enum Key {
    Space,
    Escape,
    Q, W, E, R, T, Y, U, I, O, P,
    A, S, D, F, G, H, J, K, L,
    Z, X, C, V, B, N, M
}

impl InputState {
    pub fn new() -> Self {
        InputState {
            current_keys: HashMap::new(),
            previous_keys: HashMap::new(),
        }
    }

    pub fn update(&mut self) {
        self.previous_keys = self.current_keys.clone();
        self.current_keys.clear();
    }

    pub fn set_key_down(&mut self, key: Key, pressed: bool) {
        self.current_keys.insert(key, pressed);
    }

    pub fn is_key_down(&self, key: &Key) -> bool {
        self.current_keys.get(key).copied().unwrap_or(false)
    }

    pub fn is_key_just_pressed(&self, key: &Key) -> bool {
        let current = self.current_keys.get(key).copied().unwrap_or(false);
        let previous = self.previous_keys.get(key).copied().unwrap_or(false);
        current && !previous
    }

    pub fn is_key_just_released(&self, key: &Key) -> bool {
        let current = self.current_keys.get(key).copied().unwrap_or(false);
        let previous = self.previous_keys.get(key).copied().unwrap_or(false);
        !current && previous
    }
}

pub fn init_terminal(title: &str) {
    unsafe {
        SetConsoleOutputCP(CP_UTF8);

        let h_out = GetStdHandle(STD_OUTPUT_HANDLE);
        if h_out.is_null() {
            return;
        }
        let mut mode: u32 = 0;
        if GetConsoleMode(h_out, &mut mode) != 0 {
            let _ = SetConsoleMode(h_out, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
        }

        let cursor = CONSOLE_CURSOR_INFO {
            dwSize: 100,
            bVisible: 0,
        };
        let _ = SetConsoleCursorInfo(h_out, &cursor);

        print!("\x1b]0;{}\x07", title);

        let h_icon: HICON = LoadIconW(
            GetModuleHandleW(std::ptr::null()),
            101 as *const u16,
        );
        if !h_icon.is_null() {
            let hwnd: HWND = GetConsoleWindow();
            SendMessageW(hwnd, WM_SETICON, ICON_BIG as WPARAM, h_icon as LPARAM);
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL as WPARAM, h_icon as LPARAM);
        }
    }
}

pub fn set_terminal_size(cols: i32, rows: i32) {
    print!("\x1b[8;{};{}t", rows, cols);
}

pub fn buffer_insert(string: &str, buffer: &mut String, buffer_len: &mut i32, cap: i32) {
    let len = string.len();
    if *buffer_len + len as i32 > cap {
        return;
    }
    *buffer_len += len as i32;
    buffer.push_str(string);
}

pub fn insert_directly(string: &str) {
    print!("{}", string);
}

pub fn draw_colored_buffer(string: &str, buffer: &mut String, buffer_len: &mut i32, cap: i32, color: Color, background: Color) {
    let target = Color::evaluate_alpha(color, background);
    let formatted = format!("\x1b[38;2;{};{};{}m{}\x1b[0m", target.r, target.g, target.b, string);
    buffer_insert( &formatted, buffer, buffer_len, cap);
}

pub fn draw_colored_directly(string: &str, color: Color, background: Color) {
    let target = Color::evaluate_alpha(color, background);
    let formatted = format!("\x1b[38;2;{};{};{}m{}\x1b[0m", target.r, target.g, target.b, string);
    print!("{}", formatted);
}

pub fn clear_area_buffer(buffer: &mut String, buffer_len: &mut i32, cap: i32) {
    buffer_insert("\x1b[2J", buffer, buffer_len, cap);
}

pub fn clear_area_directly() {
    print!("\x1b[2J");
}

pub fn begin_draw_buffer(buffer: &mut String, buffer_len: &mut i32, cap: i32) {
    buffer_insert("\x1b[H", buffer, buffer_len, cap);
}

pub fn begin_draw_directly() {
    print!("\x1b[H");
}

pub fn end_draw_buffer(buffer: &mut String) {
    print!("{}", buffer);
}  

pub fn restore_cursor() {
    print!("\x1b[?25h");
}