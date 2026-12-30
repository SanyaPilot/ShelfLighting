//! Color types and FastLED-compatible HSV->RGB conversion.
//!
//! Algorithm note: `hsv2rgb_rainbow`, `scale8`, and `scale8_video` are adapted
//! from FastLED (MIT License, Copyright (c) 2013 FastLED). See `NOTICE` or
//! original FastLED repository for full MIT license text.

/// 24-bit RGB pixel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0 };

    #[inline]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    #[inline]
    pub const fn is_black(self) -> bool {
        self.r == 0 && self.g == 0 && self.b == 0
    }

    #[inline]
    pub const fn scale(self, frac: u8) -> Self {
        Self {
            r: scale8(self.r, frac),
            g: scale8(self.g, frac),
            b: scale8(self.b, frac),
        }
    }

    #[inline]
    pub const fn to_wire_order(self, order: ColorOrder) -> [u8; 3] {
        match order {
            ColorOrder::Grb => [self.g, self.r, self.b],
            ColorOrder::Rgb => [self.r, self.g, self.b],
            ColorOrder::Bgr => [self.b, self.g, self.r],
        }
    }
}

/// 24-bit HSV color (0..=255 per channel).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hsv {
    pub h: u8,
    pub s: u8,
    pub v: u8,
}

impl Hsv {
    #[inline]
    pub const fn new(h: u8, s: u8, v: u8) -> Self {
        Self { h, s, v }
    }

    /// Perceptually tuned rainbow HSV -> RGB conversion (FastLED Y1 profile).
    /// Clean Rust implementation without AVR register workarounds or dead branches.
    pub fn to_rgb_rainbow(self) -> Rgb {
        let hue = self.h;
        let sat = self.s;
        let val = self.v;

        let offset8 = (hue & 0x1F) << 3;
        let third = scale8(offset8, (256u16 / 3) as u8); // max = 85

        let (mut r, mut g, mut b) = match hue >> 5 {
            // R -> O
            0 => (255 - third, third, 0),
            // O -> Y (Y1 moderate yellow boost)
            1 => (171, 85 + third, 0),
            // Y -> G (Y1)
            2 => {
                let twothirds = scale8(offset8, ((256u16 * 2) / 3) as u8); // max = 170
                (171 - twothirds, 170 + third, 0)
            }
            // G -> A
            3 => (0, 255 - third, third),
            // A -> B
            4 => {
                let twothirds = scale8(offset8, ((256u16 * 2) / 3) as u8);
                (0, 171 - twothirds, 85 + twothirds)
            }
            // B -> P
            5 => (third, 0, 255 - third),
            // P -> K
            6 => (85 + third, 0, 171 - third),
            // K -> R
            _ => (170 + third, 0, 85 - third),
        };

        if sat != 255 {
            if sat == 0 {
                r = 255;
                g = 255;
                b = 255;
            } else {
                let desat = 255 - sat;
                let desat = scale8_video(desat, desat);
                let satscale = 255 - desat;
                r = scale8(r, satscale).saturating_add(desat);
                g = scale8(g, satscale).saturating_add(desat);
                b = scale8(b, satscale).saturating_add(desat);
            }
        }

        if val != 255 {
            let v = scale8_video(val, val);
            if v == 0 {
                return Rgb::BLACK;
            }
            r = scale8(r, v);
            g = scale8(g, v);
            b = scale8(b, v);
        }

        Rgb::new(r, g, b)
    }
}

/// Wire byte order for addressable LED strips.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorOrder {
    #[default]
    Grb,
    Rgb,
    Bgr,
}

/// Scales `val` by `(scale + 1) / 256` (FastLED `scale8`).
#[inline]
pub const fn scale8(val: u8, scale: u8) -> u8 {
    (((val as u16) * ((scale as u16) + 1)) >> 8) as u8
}

/// Non-zero-preserving video scaling (FastLED `scale8_video`).
#[inline]
pub const fn scale8_video(val: u8, scale: u8) -> u8 {
    let base = (((val as u16) * (scale as u16)) >> 8) as u8;
    if val != 0 && scale != 0 {
        base + 1
    } else {
        base
    }
}
