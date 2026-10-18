//! A minimal complex number type, enough for impedances and phasors.

use std::ops::{Add, Div, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct C64 {
    pub re: f64,
    pub im: f64,
}

impl C64 {
    pub const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    /// The book's imaginary unit `j`.
    pub const J: C64 = C64::new(0.0, 1.0);

    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }

    /// Argument in (-pi, pi].
    pub fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }

    pub fn conj(self) -> Self {
        Self::new(self.re, -self.im)
    }

    pub fn recip(self) -> Self {
        let d = self.re * self.re + self.im * self.im;
        Self::new(self.re / d, -self.im / d)
    }

    pub fn norm_sqr(self) -> f64 {
        self.re * self.re + self.im * self.im
    }

    pub fn exp(self) -> Self {
        let m = self.re.exp();
        Self::new(m * self.im.cos(), m * self.im.sin())
    }

    pub fn cosh(self) -> Self {
        Self::new(self.re.cosh() * self.im.cos(), self.re.sinh() * self.im.sin())
    }

    pub fn sinh(self) -> Self {
        Self::new(self.re.sinh() * self.im.cos(), self.re.cosh() * self.im.sin())
    }

    /// tan z = sin(2x) / (cos 2x + cosh 2y) + j sinh(2y) / (cos 2x + cosh 2y).
    pub fn tan(self) -> Self {
        let (x2, y2) = (2.0 * self.re, 2.0 * self.im);
        let d = x2.cos() + y2.cosh();
        Self::new(x2.sin() / d, y2.sinh() / d)
    }

    /// Principal square root.
    pub fn sqrt(self) -> Self {
        let r = self.abs();
        let re = ((r + self.re) / 2.0).max(0.0).sqrt();
        let im = ((r - self.re) / 2.0).max(0.0).sqrt();
        Self::new(re, if self.im < 0.0 { -im } else { im })
    }
}

impl std::ops::Add<f64> for C64 {
    type Output = C64;
    fn add(self, s: f64) -> C64 {
        C64::new(self.re + s, self.im)
    }
}

impl std::ops::Sub<f64> for C64 {
    type Output = C64;
    fn sub(self, s: f64) -> C64 {
        C64::new(self.re - s, self.im)
    }
}

impl std::ops::Div<f64> for C64 {
    type Output = C64;
    fn div(self, s: f64) -> C64 {
        C64::new(self.re / s, self.im / s)
    }
}

impl From<f64> for C64 {
    fn from(re: f64) -> Self {
        Self::new(re, 0.0)
    }
}

impl Add for C64 {
    type Output = C64;
    fn add(self, o: C64) -> C64 {
        C64::new(self.re + o.re, self.im + o.im)
    }
}

impl Sub for C64 {
    type Output = C64;
    fn sub(self, o: C64) -> C64 {
        C64::new(self.re - o.re, self.im - o.im)
    }
}

impl Mul for C64 {
    type Output = C64;
    fn mul(self, o: C64) -> C64 {
        C64::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
}

impl Mul<f64> for C64 {
    type Output = C64;
    fn mul(self, s: f64) -> C64 {
        C64::new(self.re * s, self.im * s)
    }
}

impl Div for C64 {
    type Output = C64;
    fn div(self, o: C64) -> C64 {
        self * o.recip()
    }
}

impl Neg for C64 {
    type Output = C64;
    fn neg(self) -> C64 {
        C64::new(-self.re, -self.im)
    }
}
