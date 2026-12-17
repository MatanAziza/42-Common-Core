use crossterm::style::{Attribute, Color, SetAttribute, SetForegroundColor};
use std::fmt;
use std::ops::Add;

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub enum Colors {
    Red,
    Green,
    Yellow,
    Blue,
    Purple,
    Cyan,
    White,
}

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub enum Attributes {
    Reset,
    Bold,
    Italic,
}

#[derive(Clone, Copy)]
pub struct Style(Attributes, Colors);

impl fmt::Display for Style {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}{}", self.0, self.1) // reuse the existing Display impls
    }
}

impl fmt::Display for Colors {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Colors::Red => write!(f, "{}", SetForegroundColor(Color::Red)),
            Colors::Green => write!(f, "{}", SetForegroundColor(Color::Green)),
            Colors::Yellow => write!(f, "{}", SetForegroundColor(Color::Yellow)),
            Colors::Blue => write!(f, "{}", SetForegroundColor(Color::Blue)),
            Colors::Purple => write!(f, "{}", SetForegroundColor(Color::Magenta)),
            Colors::Cyan => write!(f, "{}", SetForegroundColor(Color::Cyan)),
            Colors::White => write!(f, "{}", SetForegroundColor(Color::White)),
        }
    }
}

impl fmt::Display for Attributes {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Attributes::Reset => write!(f, "{}", SetAttribute(Attribute::Reset)),
            Attributes::Bold => write!(f, "{}", SetAttribute(Attribute::Bold)),
            Attributes::Italic => write!(f, "{}", SetAttribute(Attribute::Italic)),
        }
    }
}

impl Add<Colors> for Attributes {
    type Output = Style;
    fn add(self, c: Colors) -> Style {
        Style(self, c)
    }
}
impl Add<Attributes> for Colors {
    type Output = Style;
    fn add(self, a: Attributes) -> Style {
        Style(a, self)
    }
}
