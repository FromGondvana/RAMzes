//! Draw into a separate, bounded Boot Services allocation. Firmware handles
//! the pixel format and stride, including GOP devices without a framebuffer.
use alloc::vec::Vec;
use core::fmt::{self, Write};
use uefi::{
    boot::{self, ScopedProtocol},
    proto::console::gop::{BltOp, BltPixel, BltRegion, GraphicsOutput},
};

pub const BG: u32 = 0x0e1218;
pub const SIDE: u32 = 0x141a22;
pub const PANEL: u32 = 0x161c25;
pub const LINE: u32 = 0x29323e;
pub const INK: u32 = 0xeff4fa;
pub const MUTED: u32 = 0xa0afc2;
pub const MINT: u32 = 0x65e4c4;
pub const TINT: u32 = 0x1b3535;
pub const RED: u32 = 0xff817c;
pub const GOLD: u32 = 0xffd593;
pub const BLUE: u32 = 0x7aabff;

pub type Font = &'static [u8];
pub const TEXT: Font = include_bytes!("../assets/font15.bin");
pub const BOLD: Font = include_bytes!("../assets/font18.bin");
pub const TITLE: Font = include_bytes!("../assets/font26.bin");

pub struct Screen {
    gop: ScopedProtocol<GraphicsOutput>,
    pixels: Vec<BltPixel>,
    pub w: usize,
    pub h: usize,
    origin: (usize, usize),
}

impl Screen {
    pub fn new() -> Option<Self> {
        let handle = boot::get_handle_for_protocol::<GraphicsOutput>().ok()?;
        let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle).ok()?;
        let (width, height) = gop.current_mode_info().resolution();
        if width < 800 || height < 600 {
            return None;
        }
        let (w, h) = (width.min(1440), height.min(900));
        let mut pixels = Vec::new();
        pixels.try_reserve_exact(w * h).ok()?;
        pixels.resize(w * h, BG.into());
        gop.blt(BltOp::VideoFill {
            color: BG.into(),
            dest: (0, 0),
            dims: (width, height),
        })
        .ok()?;
        Some(Self {
            gop,
            pixels,
            w,
            h,
            origin: ((width - w) / 2, (height - h) / 2),
        })
    }
    pub fn present(&mut self) -> bool {
        // Clear firmware console text outside the bounded canvas on large screens.
        let dims = self.gop.current_mode_info().resolution();
        if dims != (self.w, self.h)
            && self
                .gop
                .blt(BltOp::VideoFill {
                    color: BG.into(),
                    dest: (0, 0),
                    dims,
                })
                .is_err()
        {
            return false;
        }

        self.gop
            .blt(BltOp::BufferToVideo {
                buffer: &self.pixels,
                src: BltRegion::Full,
                dest: self.origin,
                dims: (self.w, self.h),
            })
            .is_ok()
    }
    pub fn rect(&mut self, x: usize, y: usize, w: usize, h: usize, c: u32) {
        let color = c.into();
        for row in y..(y + h).min(self.h) {
            let start = row * self.w;
            self.pixels[start + x.min(self.w)..start + (x + w).min(self.w)].fill(color);
        }
    }
    pub fn card(&mut self, x: usize, y: usize, w: usize, h: usize, c: u32) {
        for (i, d) in [5, 3, 2, 1, 1].into_iter().enumerate() {
            self.rect(x + d, y + i, w - d * 2, 1, c);
            self.rect(x + d, y + h - i - 1, w - d * 2, 1, c);
        }
        self.rect(x, y + 5, w, h - 10, c);
    }
    fn blend(&mut self, x: usize, y: usize, color: BltPixel, a: u8) {
        if a == 0 || x >= self.w || y >= self.h {
            return;
        }
        let p = &mut self.pixels[y * self.w + x];
        let mix = |old: u8, new: u8| {
            ((old as u16 * (255 - a as u16) + new as u16 * a as u16) / 255) as u8
        };
        *p = BltPixel::new(
            mix(p.red, color.red),
            mix(p.green, color.green),
            mix(p.blue, color.blue),
        )
    }
    pub fn logo(&mut self, x: usize, y: usize) {
        for (i, c) in include_bytes!("../assets/pharaoh.rgba")
            .chunks_exact(4)
            .enumerate()
        {
            self.blend(
                x + i % 64,
                y + i / 64,
                BltPixel::new(c[0], c[1], c[2]),
                c[3],
            );
        }
    }
    pub fn label(
        &mut self,
        x: usize,
        y: usize,
        font: Font,
        color: u32,
        value: impl fmt::Display,
    ) -> usize {
        let mut pen = Pen {
            screen: self,
            x,
            y,
            font,
            color: color.into(),
        };
        let _ = write!(pen, "{value}");
        pen.x
    }
}

struct Pen<'a> {
    screen: &'a mut Screen,
    x: usize,
    y: usize,
    font: Font,
    color: BltPixel,
}
impl Write for Pen<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for ch in s.chars() {
            let index = match ch {
                ' '..='~' => ch as usize - 32,
                'А'..='я' => 95 + ch as usize - 'А' as usize,
                'Ё' => 159,
                'ё' => 160,
                _ => 31,
            };
            // Variable-width masks, stored once per face. No font service or
            // heap allocation is needed while drawing a line.
            let mut glyph = self.font;
            for _ in 0..index {
                glyph = &glyph[5 + glyph[3] as usize * glyph[4] as usize..];
            }
            let left = (self.x + glyph[1] as usize).saturating_sub(128);
            let top = (self.y + glyph[2] as usize).saturating_sub(128);
            let w = glyph[3] as usize;
            for dy in 0..glyph[4] as usize {
                for dx in 0..w {
                    self.screen
                        .blend(left + dx, top + dy, self.color, glyph[5 + dy * w + dx]);
                }
            }
            self.x += glyph[0] as usize;
        }
        Ok(())
    }
}
